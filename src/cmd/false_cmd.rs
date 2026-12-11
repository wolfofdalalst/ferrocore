use std::ffi::OsString;
use std::process::ExitCode;

use common::FerroExitStatus;

pub fn run(_args: &[OsString]) -> ExitCode {
    FerroExitStatus::Failure.into()
}
