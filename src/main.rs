mod cmd;

use std::env;
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitCode;

use common::FerroExitStatus;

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
                return FerroExitStatus::Usage.into();
            }
        }
    }

    let args: Vec<OsString> = args.collect();
    match name.to_str() {
        Some("true") => cmd::true_cmd::run(&args),
        Some("false") => cmd::false_cmd::run(&args),
        _ => {
            eprintln!("unknown command: {}", name.to_string_lossy());
            return FerroExitStatus::NotFound.into();
        }
    }
}
