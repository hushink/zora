use std::fmt;

/// An error found while validating a command tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildError {
    path: Vec<String>,
    message: String,
}

impl BuildError {
    pub(crate) fn new(path: &[String], message: impl Into<String>) -> Self {
        Self {
            path: path.to_vec(),
            message: message.into(),
        }
    }

    /// Returns the command path where the error was found.
    pub fn path(&self) -> &[String] {
        &self.path
    }
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.path.is_empty() {
            write!(f, "{}", self.message)
        } else {
            write!(f, "{}: {}", self.path.join(" "), self.message)
        }
    }
}

impl std::error::Error for BuildError {}

/// A command-line usage error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageError {
    message: String,
    path: Option<Vec<String>>,
}

impl UsageError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            path: None,
        }
    }

    pub(crate) fn with_path(mut self, path: &[String]) -> Self {
        if self.path.is_none() {
            self.path = Some(path.to_vec());
        }
        self
    }

    /// Returns the error message.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns the command path associated with this error, if known.
    pub fn path(&self) -> Option<&[String]> {
        self.path.as_deref()
    }
}

impl fmt::Display for UsageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for UsageError {}

/// A runtime error returned by a command handler.
#[derive(Debug)]
pub struct RuntimeError {
    source: Box<dyn std::error::Error + Send + Sync>,
    exit_code: Option<crate::ExitCode>,
}

impl RuntimeError {
    /// Creates a runtime error from any thread-safe error.
    pub fn new(source: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Self {
        Self {
            source: source.into(),
            exit_code: None,
        }
    }

    /// Sets the process exit code reported for this error.
    pub fn with_exit_code(mut self, exit_code: impl Into<crate::ExitCode>) -> Self {
        self.exit_code = Some(exit_code.into());
        self
    }

    /// Returns the process exit code for this error.
    pub fn exit_code(&self) -> crate::ExitCode {
        self.exit_code.unwrap_or(crate::ExitCode::FAILURE)
    }
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.source.fmt(f)
    }
}

impl std::error::Error for RuntimeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source.source()
    }
}

impl From<String> for RuntimeError {
    fn from(message: String) -> Self {
        Self::new(message)
    }
}

impl From<&str> for RuntimeError {
    fn from(message: &str) -> Self {
        Self::new(message.to_owned())
    }
}

impl From<Box<dyn std::error::Error + Send + Sync>> for RuntimeError {
    fn from(source: Box<dyn std::error::Error + Send + Sync>) -> Self {
        Self::new(source)
    }
}

/// An error produced while building, parsing, or running a command.
#[derive(Debug)]
pub enum Error {
    /// The command tree is invalid.
    Build(BuildError),
    /// The command line could not be parsed.
    Usage(UsageError),
    /// A command handler failed.
    Runtime(RuntimeError),
}

impl Error {
    /// Returns the process exit code associated with this error.
    pub fn exit_code(&self) -> crate::ExitCode {
        match self {
            Self::Build(_) | Self::Usage(_) => crate::ExitCode::USAGE,
            Self::Runtime(error) => error.exit_code(),
        }
    }
}

impl From<RuntimeError> for Error {
    fn from(error: RuntimeError) -> Self {
        Self::Runtime(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Build(error) => write!(f, "invalid command: {error}"),
            Self::Usage(error) => error.fmt(f),
            Self::Runtime(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Build(error) => Some(error),
            Self::Usage(error) => Some(error),
            Self::Runtime(error) => std::error::Error::source(error),
        }
    }
}
