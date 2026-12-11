use common::{SoleFlag, sole_flag};
use std::ffi::OsString;
use std::process::ExitCode;

use common::FerroExitStatus;

pub fn run(args: &[OsString]) -> ExitCode {
    match sole_flag(args) {
        Some(SoleFlag::Help) => println!("Usage: false [IGNORED ARGUMENTS]\nExit with status 1."),
        Some(SoleFlag::Version) => println!("ferrocore false {}", env!("CARGO_PKG_VERSION")),
        None => {}
    }
    FerroExitStatus::Failure.into()
}
