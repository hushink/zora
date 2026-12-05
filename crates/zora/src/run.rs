use std::ffi::OsString;
use std::io::Write;

use crate::{Command, Error, ExitCode, Parsed};

/// The result of running a command without performing I/O.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The target command executed successfully.
    Success,
    /// Help was requested for the command at this path.
    Help {
        /// The command path from the root command to the command help was
        /// requested for.
        path: Vec<String>,
    },
    /// Version information was requested.
    Version,
    /// Version information was requested for the command at this path.
    VersionForPath {
        /// The command path from the root command to the target command.
        path: Vec<String>,
    },
    /// Completion protocol output was produced.
    Complete(crate::CompletionResult),
    /// A shell completion script was requested.
    CompletionScript {
        /// The target shell.
        shell: crate::Shell,
        /// Whether descriptions should be omitted from the script.
        no_descriptions: bool,
    },
    /// Help for the built-in `completion` subcommand was requested.
    CompletionHelp,
}

impl Command {
    /// Parses and executes a command without performing any I/O.
    pub fn try_run_from<I, S>(&self, args: I) -> std::result::Result<Outcome, Error>
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        match self.try_parse_from(args)? {
            Parsed::Run(invocation) => {
                let mut sink = std::io::sink();
                let _ = self.execute_with_io(invocation, &mut sink)?;
                Ok(Outcome::Success)
            }
            Parsed::Help { path } => Ok(Outcome::Help { path }),
            Parsed::Version => Ok(Outcome::Version),
            Parsed::VersionForPath { path } => Ok(Outcome::VersionForPath { path }),
            Parsed::Complete(result) => Ok(Outcome::Complete(result)),
            Parsed::CompletionScript {
                shell,
                no_descriptions,
            } => Ok(Outcome::CompletionScript {
                shell,
                no_descriptions,
            }),
            Parsed::CompletionHelp => Ok(Outcome::CompletionHelp),
        }
    }

    /// Parses, executes, and renders output to the provided writers.
    ///
    /// Errors are printed to `err` and converted into an exit code.
    pub fn run_with_io<I, S>(&self, args: I, out: &mut dyn Write, err: &mut dyn Write) -> ExitCode
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        match self.try_parse_from(args) {
            Ok(Parsed::Run(invocation)) => match self.execute_with_io(invocation, err) {
                Ok(_) => ExitCode::SUCCESS,
                Err(error) => report_error(self, error, err),
            },
            Ok(Parsed::Help { path }) => {
                let _ = self.render_help_for_path(&path, out);
                ExitCode::SUCCESS
            }
            Ok(Parsed::Version) => {
                let _ = self.render_version_to(out);
                ExitCode::SUCCESS
            }
            Ok(Parsed::VersionForPath { path }) => {
                let _ = self.render_version_for_path(&path, out);
                ExitCode::SUCCESS
            }
            Ok(Parsed::Complete(result)) => {
                let _ = result.render_to(out);
                ExitCode::SUCCESS
            }
            Ok(Parsed::CompletionScript {
                shell,
                no_descriptions,
            }) => {
                let _ = self.render_completion_script_to(shell, no_descriptions, out);
                ExitCode::SUCCESS
            }
            Ok(Parsed::CompletionHelp) => {
                let _ = self.render_completion_help_to(out);
                ExitCode::SUCCESS
            }
            Err(error) => report_error(self, error, err),
        }
    }

    /// Parses and executes a command, writing to stdout and stderr.
    pub fn run_from<I, S>(&self, args: I) -> ExitCode
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        let stdout = std::io::stdout();
        let stderr = std::io::stderr();
        let mut out = stdout.lock();
        let mut err = stderr.lock();
        self.run_with_io(args, &mut out, &mut err)
    }

    /// Parses and executes a command using the process arguments.
    pub fn run(&self) -> ExitCode {
        self.run_from(std::env::args_os())
    }
}

pub(crate) fn report_error(command: &Command, error: Error, err: &mut dyn Write) -> ExitCode {
    if command.silence_errors {
        return error.exit_code();
    }

    let _ = writeln!(err, "error: {error}");
    if !command.silence_usage && matches!(&error, Error::Usage(_) | Error::Build(_)) {
        let usage_line = match &error {
            Error::Usage(usage) => usage
                .path()
                .and_then(|path| command.usage_for_path_line(path)),
            _ => None,
        }
        .unwrap_or_else(|| command.usage_line());
        let _ = writeln!(err, "{usage_line}");
    }
    if matches!(&error, Error::Runtime(_)) {
        let mut source = std::error::Error::source(&error);
        while let Some(cause) = source {
            let _ = writeln!(err, "caused by: {cause}");
            source = cause.source();
        }
    }
    error.exit_code()
}
