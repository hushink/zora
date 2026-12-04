//! zora is a modern, cobra-inspired command-line framework for Rust.
//!
//! This crate is under active development.

#![deny(missing_docs)]
#![deny(unsafe_code)]

pub mod args;

#[cfg(feature = "async")]
mod asynch;

mod color;
mod command;
mod completion;
mod context;
mod error;
mod exit;
mod flag;
mod group;
mod help;
mod matches;
mod parse;
mod positional;
mod run;
mod suggest;
mod value;

#[cfg(feature = "async")]
pub use asynch::{BoxFuture, boxed_future};

pub use color::ColorChoice;
pub use command::Command;
pub use completion::{Candidate, CompletionCtx, CompletionResult, Directive, Shell};
pub use context::Ctx;
pub use error::{BuildError, Error, RuntimeError, UsageError};
pub use exit::ExitCode;
pub use flag::Flag;
pub use group::Group;
pub use help::{DefaultHelpRenderer, HelpRenderer, HelpSection};
pub use matches::{Invocation, Matches, TypeMismatch, ValueSource};
pub use parse::Parsed;
pub use positional::{NumArgs, Positional};
pub use run::Outcome;
pub use value::ValueParser;

/// A result type for command handlers and parsing.
pub type Result<T = ()> = std::result::Result<T, Error>;

/// Common imports for building commands.
pub mod prelude {
    pub use crate::{
        Command, Ctx, ExitCode, Flag, Group, Outcome, Parsed, Positional, Result, ValueParser,
    };
}
