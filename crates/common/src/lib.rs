use std::process::{ExitCode, Termination};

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
