use common::{SoleFlag, sole_flag};
use std::ffi::OsString;

use common::FerroExitCode;

pub fn run(args: &[OsString]) -> FerroExitCode {
    match sole_flag(args) {
        Some(SoleFlag::Help) => println!("Usage: false [IGNORED ARGUMENTS]\nExit with status 1."),
        Some(SoleFlag::Version) => println!("ferrocore false {}", env!("CARGO_PKG_VERSION")),
        None => {}
    }
    FerroExitCode::Failure
}
