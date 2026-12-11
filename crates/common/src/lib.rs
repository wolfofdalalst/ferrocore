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
pub enum FerroExitStatus {
    Success = 0,
    Failure = 1,
    Usage = 2,
    NotExecutable = 126,
    NotFound = 127,
}
impl From<FerroExitStatus> for ExitCode {
    fn from(status: FerroExitStatus) -> Self {
        ExitCode::from(status as u8)
    }
}
impl Termination for FerroExitStatus {
    fn report(self) -> ExitCode {
        self.into()
    }
}
