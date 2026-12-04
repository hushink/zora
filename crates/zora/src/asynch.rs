//! Async execution support (enabled by the `async` feature).

use std::future::Future;
use std::pin::Pin;

use crate::{Command, Ctx, Error, ExitCode, Invocation, Outcome, Parsed, Result, UsageError};

/// A boxed future returned by async command handlers.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Boxes a future so it can be returned from an async command handler.
pub fn boxed_future<'a, T: Send + 'a>(
    future: impl Future<Output = T> + Send + 'a,
) -> BoxFuture<'a, T> {
    Box::pin(future)
}

pub(crate) type AsyncAction =
    Box<dyn for<'a> Fn(&'a Ctx<'a>) -> BoxFuture<'a, Result<()>> + Send + Sync>;

impl Command {
    pub(crate) fn has_async(&self) -> bool {
        self.async_action.is_some()
            || self.async_persistent_pre_run.is_some()
            || self.async_pre_run.is_some()
            || self.async_post_run.is_some()
            || self.async_persistent_post_run.is_some()
    }

    /// Executes a parsed invocation using async handlers.
    pub async fn execute_async(&self, invocation: Invocation) -> Result<ExitCode> {
        for warning in invocation.warnings() {
            eprintln!("{warning}");
        }

        let Some(commands) = self.command_path(invocation.path()) else {
            return Err(Error::Usage(UsageError::new("unknown command path")));
        };

        let context = Ctx {
            path: invocation.path(),
            matches: invocation.matches(),
        };

        for command in &commands {
            if let Some(hook) = &command.persistent_pre_run {
                hook(&context)?;
            }
            if let Some(hook) = &command.async_persistent_pre_run {
                hook(&context).await?;
            }
        }

        let Some(target) = commands.last() else {
            return Err(Error::Usage(UsageError::new("unknown command path")));
        };
        if let Some(hook) = &target.pre_run {
            hook(&context)?;
        }
        if let Some(hook) = &target.async_pre_run {
            hook(&context).await?;
        }
        if let Some(action) = &target.action {
            action(&context)?;
        }
        if let Some(action) = &target.async_action {
            action(&context).await?;
        }
        if let Some(hook) = &target.post_run {
            hook(&context)?;
        }
        if let Some(hook) = &target.async_post_run {
            hook(&context).await?;
        }

        for command in commands.iter().rev() {
            if let Some(hook) = &command.persistent_post_run {
                hook(&context)?;
            }
            if let Some(hook) = &command.async_persistent_post_run {
                hook(&context).await?;
            }
        }

        Ok(ExitCode::SUCCESS)
    }

    /// Parses and executes a command without performing any I/O.
    pub async fn try_run_async_from<I, S>(&self, args: I) -> std::result::Result<Outcome, Error>
    where
        I: IntoIterator<Item = S>,
        S: Into<std::ffi::OsString>,
    {
        match self.try_parse_from(args)? {
            Parsed::Run(invocation) => {
                let _ = self.execute_async(invocation).await?;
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

    /// Parses and executes a command, writing to stdout and stderr.
    pub async fn run_async_from<I, S>(&self, args: I) -> ExitCode
    where
        I: IntoIterator<Item = S>,
        S: Into<std::ffi::OsString>,
    {
        match self.try_run_async_from(args).await {
            Ok(Outcome::Success) => ExitCode::SUCCESS,
            Ok(Outcome::Help { path }) => {
                let mut out = std::io::stdout();
                let _ = self.render_help_for_path(&path, &mut out);
                ExitCode::SUCCESS
            }
            Ok(Outcome::Version) => {
                let mut out = std::io::stdout();
                let _ = self.render_version_to(&mut out);
                ExitCode::SUCCESS
            }
            Ok(Outcome::VersionForPath { path }) => {
                let mut out = std::io::stdout();
                let _ = self.render_version_for_path(&path, &mut out);
                ExitCode::SUCCESS
            }
            Ok(Outcome::Complete(result)) => {
                let mut out = std::io::stdout();
                let _ = result.render_to(&mut out);
                ExitCode::SUCCESS
            }
            Ok(Outcome::CompletionScript {
                shell,
                no_descriptions,
            }) => {
                let mut out = std::io::stdout();
                let _ = self.render_completion_script_to(shell, no_descriptions, &mut out);
                ExitCode::SUCCESS
            }
            Ok(Outcome::CompletionHelp) => {
                let mut out = std::io::stdout();
                let _ = self.render_completion_help_to(&mut out);
                ExitCode::SUCCESS
            }
            Err(error) => {
                let mut err = std::io::stderr();
                crate::run::report_error(self, error, &mut err)
            }
        }
    }

    /// Parses and executes a command using the process arguments.
    pub async fn run_async(&self) -> ExitCode {
        self.run_async_from(std::env::args_os()).await
    }
}
