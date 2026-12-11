use std::ffi::OsString;
use std::process::{ExitCode, Termination};

pub enum SoleFlag {
    Help,
    Version,
}

pub fn sole_flag(args: &[OsString]) -> Option<SoleFlag> {
    match args {
        [a] if a == "--help" => Some(SoleFlag::Help),
        [a] if a == "--version" => Some(SoleFlag::Version),
        _ => None,
    }
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FerroExitCode {
    Success = 0,
    Failure = 1,
    Usage = 2,
    NotExecutable = 126,
    NotFound = 127,
}

impl From<FerroExitCode> for ExitCode {
    fn from(status: FerroExitCode) -> Self {
        ExitCode::from(status as u8)
    }
}

impl Termination for FerroExitCode {
    fn report(self) -> ExitCode {
        self.into()
    }
}
