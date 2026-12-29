mod cmd;

use common::FerroExitCode;
use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = env::args_os();
    let argv0 = args.next().unwrap_or_default();

    let mut name: OsString = Path::new(&argv0)
        .file_name()
        .unwrap_or_default()
        .to_os_string();

    if name == "ferrocore" {
        match args.next() {
            Some(n) => name = n,
            None => {
                eprintln!("usage: ferrocore <command> [<args>]");
                return ExitCode::from(FerroExitCode::Failure);
            }
        }
    }

    let args: Vec<OsString> = args.collect();
    let status = match name.to_str() {
        Some("true") => cmd::true_cmd::run(&args),
        Some("false") => cmd::false_cmd::run(&args),
        Some("yes") => cmd::yes_cmd::run(&args),
        Some("echo") => cmd::echo_cmd::run(&args),
        Some("pwd") => cmd::pwd_cmd::run(&args),
        _ => {
            eprintln!("unknown command: {}", name.to_string_lossy());
            FerroExitCode::NotFound
        }
    };

    ExitCode::from(status)
}
