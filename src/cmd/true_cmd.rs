use common::{SoleFlag, sole_flag};
use std::ffi::OsString;
use std::process::ExitCode;

use common::FerroExitStatus;

pub fn run(args: &[OsString]) -> ExitCode {
    match sole_flag(args) {
        Some(SoleFlag::Help) => println!("Usage: true [IGNORED ARGUMENTS]\nExit with status 0."),
        Some(SoleFlag::Version) => println!("ferrocore true {}", env!("CARGO_PKG_VERSION")),
        None => {}
    }
    FerroExitStatus::Success.into()
}
