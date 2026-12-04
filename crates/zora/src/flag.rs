use crate::ValueParser;
use std::ffi::OsString;

/// A command-line flag.
pub struct Flag {
    pub(crate) name: String,
    pub(crate) short: Option<char>,
    pub(crate) required: bool,
    pub(crate) default_value: Option<OsString>,
    pub(crate) help: Option<String>,
    pub(crate) deprecated: Option<String>,
    pub(crate) multiple: bool,
    pub(crate) value_delimiter: Option<char>,
    pub(crate) possible_values: Vec<String>,
    pub(crate) complete_values: Option<crate::completion::CompleteFn>,
    pub(crate) parser: ValueParser,
}

impl Flag {
    /// Creates a flag with the given long name and value parser.
    pub fn new(name: impl Into<String>, parser: ValueParser) -> Self {
        Self {
            name: name.into(),
            short: None,
            required: false,
            default_value: None,
            help: None,
            deprecated: None,
            multiple: false,
            value_delimiter: None,
            possible_values: Vec::new(),
            complete_values: None,
            parser,
        }
    }

    /// Sets a callback that supplies dynamic completions for this flag's value.
    pub fn complete_values<F>(mut self, complete: F) -> Self
    where
        F: for<'a, 'b> Fn(&'b crate::CompletionCtx<'a>) -> crate::CompletionResult + 'static,
    {
        self.complete_values = Some(Box::new(complete));
        self
    }

    /// Allows the flag to accept multiple values by repeating it.
    pub fn multiple(mut self) -> Self {
        self.multiple = true;
        self
    }

    /// Splits each value on `delimiter` into multiple values.
    pub fn value_delimiter(mut self, delimiter: char) -> Self {
        self.value_delimiter = Some(delimiter);
        self
    }

    /// Restricts the flag to the provided values.
    pub fn possible_values<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.possible_values = values.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the description shown in help output.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Marks the flag as deprecated with an explanatory message.
    pub fn deprecated(mut self, message: impl Into<String>) -> Self {
        self.deprecated = Some(message.into());
        self
    }

    /// Returns the flag's long name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Sets a single-character shorthand for this flag.
    pub fn short(mut self, short: char) -> Self {
        self.short = Some(short);
        self
    }

    /// Marks this flag as required.
    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    /// Sets the default value for this flag.
    pub fn default_value(mut self, value: impl Into<OsString>) -> Self {
        self.default_value = Some(value.into());
        self
    }
}
