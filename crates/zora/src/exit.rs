use std::fmt;

/// A process exit code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExitCode(u8);

impl ExitCode {
    /// Successful execution.
    pub const SUCCESS: Self = Self(0);
    /// A generic runtime failure.
    pub const FAILURE: Self = Self(1);
    /// A command-line usage error.
    pub const USAGE: Self = Self(2);

    /// Creates an exit code from a raw value.
    pub fn new(code: u8) -> Self {
        Self(code)
    }

    /// Returns the raw exit code value.
    pub fn code(self) -> u8 {
        self.0
    }
}

impl From<u8> for ExitCode {
    fn from(code: u8) -> Self {
        Self(code)
    }
}

impl From<ExitCode> for std::process::ExitCode {
    fn from(code: ExitCode) -> Self {
        std::process::ExitCode::from(code.0)
    }
}

impl std::process::Termination for ExitCode {
    fn report(self) -> std::process::ExitCode {
        self.into()
    }
}

impl fmt::Display for ExitCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
