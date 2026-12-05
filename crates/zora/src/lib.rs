//! zora is a modern, cobra-inspired command-line framework for Rust.
//!
//! Build a command tree, attach flags and positionals, and let zora handle
//! parsing, help, errors, completion, and lifecycle hooks.
//!
//! # Examples
//!
//! ```
//! use zora::{Command, Flag, Parsed, ValueParser};
//!
//! let command = Command::new("greet")
//!     .about("Greet someone")
//!     .flag(Flag::new("shout", ValueParser::bool()).short('s'))
//!     .action(|ctx| {
//!         assert!(ctx.matches.get_flag("shout"));
//!         Ok(())
//!     });
//!
//! match command.try_parse_from(["greet", "--shout"]).unwrap() {
//!     Parsed::Run(invocation) => {
//!         let _ = command.execute(invocation).unwrap();
//!     }
//!     other => panic!("expected a runnable invocation, got {other:?}"),
//! }
//! ```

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
pub use context::{Ctx, CtxReader, CtxWriter};
pub use error::{BuildError, Error, RuntimeError, UsageError};
pub use exit::ExitCode;
pub use flag::Flag;
pub use group::Group;
pub use help::{
    DefaultHelpRenderer, DefaultUsageRenderer, HelpRenderer, HelpSection, UsageRenderer,
};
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

/// Items used by derive macros.
#[doc(hidden)]
pub mod __private {
    /// Applies a derived struct's fields to an existing command.
    pub trait Flatten {
        /// Applies the struct's fields to `command`.
        fn flatten_into(command: crate::Command) -> crate::Command;
    }
}
