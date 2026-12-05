use std::any::Any;
use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;

/// Where a matched value came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueSource {
    /// The value was provided on the command line.
    CommandLine,
    /// The value came from the flag's default.
    Default,
    /// The value came from the flag's environment variable.
    Env,
}

pub(crate) struct ParsedValue {
    pub(crate) raw: OsString,
    pub(crate) value: Box<dyn Any + Send + Sync>,
    pub(crate) source: ValueSource,
}

impl fmt::Debug for ParsedValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ParsedValue")
            .field("raw", &self.raw.to_string_lossy())
            .finish_non_exhaustive()
    }
}

/// An error returned when a matched value has an unexpected type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeMismatch {
    flag: String,
    expected: &'static str,
}

impl fmt::Display for TypeMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the value for '--{}' has a different type than {}",
            self.flag, self.expected
        )
    }
}

impl std::error::Error for TypeMismatch {}

/// Parsed command-line values for the executed command.
#[derive(Debug, Default)]
pub struct Matches {
    pub(crate) flags: HashMap<String, Vec<ParsedValue>>,
    pub(crate) positionals: HashMap<String, Vec<OsString>>,
    pub(crate) args_len_at_dash: Option<usize>,
    pub(crate) external_subcommand: Option<(String, Vec<OsString>)>,
}

impl Matches {
    /// Returns whether a boolean flag was set to true.
    pub fn get_flag(&self, name: &str) -> bool {
        self.flags
            .get(name)
            .and_then(|values| values.last())
            .is_some_and(|parsed| {
                let raw = parsed.raw.to_string_lossy();
                raw.eq_ignore_ascii_case("true") || raw == "1"
            })
    }

    /// Returns the typed value of a flag, if it was provided.
    ///
    /// Returns `None` when the flag is absent or its value has a different
    /// type than `T`.
    ///
    /// # Examples
    ///
    /// ```
    /// use zora::{Command, Flag, Parsed, ValueParser};
    ///
    /// let command = Command::new("app")
    ///     .flag(Flag::new("port", ValueParser::u16()))
    ///     .action(|_| Ok(()));
    /// let invocation = match command.try_parse_from(["app", "--port", "8080"]).unwrap() {
    ///     Parsed::Run(invocation) => invocation,
    ///     other => panic!("expected a runnable invocation, got {other:?}"),
    /// };
    ///
    /// assert_eq!(
    ///     invocation.matches().get_one::<u16>("port").copied(),
    ///     Some(8080)
    /// );
    /// ```
    pub fn get_one<T: 'static>(&self, name: &str) -> Option<&T> {
        self.flags.get(name)?.last()?.value.downcast_ref::<T>()
    }

    /// Returns all typed values of a flag, reporting type mismatches.
    pub fn try_get_many<T: 'static>(
        &self,
        name: &str,
    ) -> std::result::Result<impl Iterator<Item = &T>, TypeMismatch> {
        let values: &[ParsedValue] = self.flags.get(name).map_or(&[], Vec::as_slice);
        if values
            .iter()
            .any(|parsed| parsed.value.downcast_ref::<T>().is_none())
        {
            return Err(TypeMismatch {
                flag: name.to_owned(),
                expected: std::any::type_name::<T>(),
            });
        }
        Ok(values
            .iter()
            .filter_map(|parsed| parsed.value.downcast_ref::<T>()))
    }

    /// Returns the typed value of a flag, reporting type mismatches.
    pub fn try_get_one<T: 'static>(
        &self,
        name: &str,
    ) -> std::result::Result<Option<&T>, TypeMismatch> {
        let Some(parsed) = self.flags.get(name).and_then(|values| values.last()) else {
            return Ok(None);
        };
        parsed
            .value
            .downcast_ref::<T>()
            .map(Some)
            .ok_or_else(|| TypeMismatch {
                flag: name.to_owned(),
                expected: std::any::type_name::<T>(),
            })
    }

    /// Returns all typed values of a flag, in command-line order.
    pub fn get_many<T: 'static>(&self, name: &str) -> impl Iterator<Item = &T> {
        self.flags
            .get(name)
            .into_iter()
            .flatten()
            .filter_map(|parsed| parsed.value.downcast_ref::<T>())
    }

    /// Returns how many times a counted flag was provided.
    pub fn get_count(&self, name: &str) -> usize {
        self.flags.get(name).map_or(0, Vec::len)
    }

    /// Returns where the value for a flag came from, if it was provided.
    pub fn value_source(&self, name: &str) -> Option<ValueSource> {
        self.flags.get(name)?.last().map(|parsed| parsed.source)
    }

    /// Returns the first value of a positional argument, if provided.
    pub fn get_positional(&self, name: &str) -> Option<&OsStr> {
        self.positionals
            .get(name)
            .and_then(|values| values.first())
            .map(OsString::as_os_str)
    }

    /// Returns every value of a positional argument, in command-line order.
    pub fn get_positional_many(&self, name: &str) -> &[OsString] {
        self.positionals.get(name).map(Vec::as_slice).unwrap_or(&[])
    }

    /// Returns the captured external subcommand and its raw arguments.
    pub fn external_subcommand(&self) -> Option<(&str, &[OsString])> {
        self.external_subcommand
            .as_ref()
            .map(|(name, args)| (name.as_str(), args.as_slice()))
    }

    /// Returns the number of positional arguments before a `--` terminator.
    ///
    /// Returns `None` when `--` was not present.
    pub fn args_len_at_dash(&self) -> Option<usize> {
        self.args_len_at_dash
    }
}

/// A parsed command ready to be executed.
#[derive(Debug)]
pub struct Invocation {
    path: Vec<String>,
    matches: Matches,
    warnings: Vec<String>,
}

impl Invocation {
    pub(crate) fn new(path: Vec<String>, matches: Matches, warnings: Vec<String>) -> Self {
        Self {
            path,
            matches,
            warnings,
        }
    }

    /// Returns the command path from the root command to the target command.
    pub fn path(&self) -> &[String] {
        &self.path
    }

    /// Returns the parsed values for the target command.
    pub fn matches(&self) -> &Matches {
        &self.matches
    }

    pub(crate) fn warnings(&self) -> &[String] {
        &self.warnings
    }
}
