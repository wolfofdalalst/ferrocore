use common::{FerroExitCode, SoleFlag, sole_flag};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, PathBuf};

pub fn run(args: &[OsString]) -> FerroExitCode {
    match sole_flag(args) {
        Some(SoleFlag::Help) => {
            println!("Usage: pwd [-L|-P]");
            return FerroExitCode::Success;
        }
        Some(SoleFlag::Version) => {
            println!("ferrocore pwd {}", env!("CARGO_PKG_VERSION"));
            return FerroExitCode::Success;
        }
        None => {}
    }

    let physical = match parse_flags(args) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("pwd: {e}");
            return FerroExitCode::Failure;
        }
    };

    let path = if physical {
        env::current_dir()
    } else {
        logical_pwd().map(Ok).unwrap_or_else(env::current_dir)
    };

    let Ok(path) = path else {
        eprintln!("pwd: failed to get current directory");
        return FerroExitCode::Failure;
    };

    let mut out = io::stdout().lock();
    if out.write_all(path.as_os_str().as_bytes()).is_err() || out.write_all(b"\n").is_err() {
        return FerroExitCode::Failure;
    }

    FerroExitCode::Success
}

fn parse_flags(args: &[OsString]) -> Result<bool, String> {
    let mut physical = false;
    for arg in args {
        match arg.as_bytes() {
            b"-P" | b"--physical" => physical = true,
            b"-L" | b"--logical" => physical = false,
            b"--" => break,
            other if other.starts_with(b"-") => {
                return Err(format!("invalid option: {}", arg.to_string_lossy()));
            }
            _ => break,
        }
    }
    Ok(physical)
}

fn logical_pwd() -> Option<PathBuf> {
    let pwd = PathBuf::from(env::var_os("PWD")?);
    let clean = pwd.is_absolute()
        && !pwd
            .components()
            .any(|c| matches!(c, Component::CurDir | Component::ParentDir));

    if !clean {
        return None;
    }

    let pwd_meta = fs::metadata(&pwd).ok()?;
    let dot_meta = fs::metadata(".").ok()?;
    (pwd_meta.dev() == dot_meta.dev() && pwd_meta.ino() == dot_meta.ino()).then_some(pwd)
}
