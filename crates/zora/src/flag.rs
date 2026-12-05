use crate::ValueParser;
use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};

/// A command-line flag.
pub struct Flag {
    pub(crate) name: String,
    pub(crate) aliases: Vec<String>,
    pub(crate) value_name: Option<String>,
    pub(crate) short: Option<char>,
    pub(crate) required: bool,
    pub(crate) require_equals: bool,
    pub(crate) default_value: Option<OsString>,
    pub(crate) default_missing_value: Option<OsString>,
    pub(crate) env: Option<String>,
    pub(crate) help: Option<String>,
    pub(crate) help_group: Option<String>,
    pub(crate) hide_default_value: bool,
    pub(crate) hide_env: bool,
    pub(crate) hide_possible_values: bool,
    pub(crate) hide_aliases: bool,
    pub(crate) hidden: bool,
    pub(crate) deprecated: Option<String>,
    pub(crate) multiple: bool,
    pub(crate) value_delimiter: Option<char>,
    pub(crate) possible_values: Vec<String>,
    pub(crate) complete_values: Option<crate::completion::CompleteFn>,
    pub(crate) parser: ValueParser,
    pub(crate) annotations: BTreeMap<String, String>,
    pub(crate) overrides: Vec<String>,
}

impl Flag {
    /// Creates a flag with the given long name and value parser.
    ///
    /// # Examples
    ///
    /// ```
    /// use zora::{Flag, ValueParser};
    ///
    /// let verbose = Flag::new("verbose", ValueParser::bool()).short('v');
    /// assert_eq!(verbose.name(), "verbose");
    /// assert_eq!(verbose.short_char(), Some('v'));
    /// ```
    pub fn new(name: impl Into<String>, parser: ValueParser) -> Self {
        Self {
            name: name.into(),
            aliases: Vec::new(),
            value_name: None,
            short: None,
            required: false,
            require_equals: false,
            default_value: None,
            default_missing_value: None,
            env: None,
            help: None,
            help_group: None,
            hide_default_value: false,
            hide_env: false,
            hide_possible_values: false,
            hide_aliases: false,
            hidden: false,
            deprecated: None,
            multiple: false,
            value_delimiter: None,
            possible_values: Vec::new(),
            complete_values: None,
            parser,
            annotations: BTreeMap::new(),
            overrides: Vec::new(),
        }
    }

    /// Declares a mutually overriding flag.
    ///
    /// When both flags occur on the command line, the last occurrence wins.
    /// Defaults and environment fallbacks of the overridden flag are discarded.
    pub fn overrides_with(mut self, name: impl Into<String>) -> Self {
        self.overrides.push(name.into());
        self
    }

    /// Returns the flags this flag overrides.
    pub fn overrides(&self) -> &[String] {
        &self.overrides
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

    /// Assigns this flag to a help group.
    pub fn help_group(mut self, id: impl Into<String>) -> Self {
        self.help_group = Some(id.into());
        self
    }

    /// Returns the flag's help group identifier.
    pub fn help_group_id(&self) -> Option<&str> {
        self.help_group.as_deref()
    }

    /// Adds a long alias accepted in place of the flag name.
    pub fn alias(mut self, alias: impl Into<String>) -> Self {
        self.aliases.push(alias.into());
        self
    }

    /// Returns the flag's long aliases.
    pub fn aliases(&self) -> &[String] {
        &self.aliases
    }

    pub(crate) fn matches_long_name(&self, name: &str, normalize: bool) -> bool {
        if !normalize {
            return self.name == name || self.aliases.iter().any(|alias| alias == name);
        }
        let target = name.replace('_', "-");
        self.name.replace('_', "-") == target
            || self
                .aliases
                .iter()
                .any(|alias| alias.replace('_', "-") == target)
    }

    /// Hides the default value from help and generated human-readable docs.
    pub fn hide_default_value(mut self) -> Self {
        self.hide_default_value = true;
        self
    }

    /// Hides the environment variable from help and generated human-readable docs.
    pub fn hide_env(mut self) -> Self {
        self.hide_env = true;
        self
    }

    /// Hides possible values from help and generated human-readable docs.
    pub fn hide_possible_values(mut self) -> Self {
        self.hide_possible_values = true;
        self
    }

    /// Hides long aliases from help and generated human-readable docs.
    pub fn hide_aliases(mut self) -> Self {
        self.hide_aliases = true;
        self
    }

    /// Returns whether the default value is hidden from human-readable output.
    pub fn hides_default_value(&self) -> bool {
        self.hide_default_value
    }

    /// Returns whether the environment variable is hidden from human-readable output.
    pub fn hides_env(&self) -> bool {
        self.hide_env
    }

    /// Returns whether possible values are hidden from human-readable output.
    pub fn hides_possible_values(&self) -> bool {
        self.hide_possible_values
    }

    /// Returns whether long aliases are hidden from human-readable output.
    pub fn hides_aliases(&self) -> bool {
        self.hide_aliases
    }

    /// Marks the flag as deprecated with an explanatory message.
    pub fn deprecated(mut self, message: impl Into<String>) -> Self {
        self.deprecated = Some(message.into());
        self
    }

    /// Hides the flag from help output and completion.
    pub fn hidden(mut self) -> Self {
        self.hidden = true;
        self
    }

    /// Returns whether the flag is hidden from help and completion.
    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// Returns the flag's long name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Sets the placeholder shown for the flag's value in help output.
    pub fn value_name(mut self, value_name: impl Into<String>) -> Self {
        self.value_name = Some(value_name.into());
        self
    }

    /// Returns the placeholder shown for the flag's value.
    pub fn value_name_text(&self) -> Option<&str> {
        self.value_name.as_deref()
    }

    /// Returns the flag's shorthand character.
    pub fn short_char(&self) -> Option<char> {
        self.short
    }

    /// Returns the flag's help description.
    pub fn help_text(&self) -> Option<&str> {
        self.help.as_deref()
    }

    /// Returns whether the flag is required.
    pub fn is_required(&self) -> bool {
        self.required
    }

    /// Requires long-form values to use `--flag=<value>`.
    ///
    /// A bare `--flag` is accepted when a default missing value is set.
    pub fn require_equals(mut self) -> Self {
        self.require_equals = true;
        self
    }

    /// Returns whether the long form requires an equals sign before the value.
    pub fn requires_equals(&self) -> bool {
        self.require_equals
    }

    /// Returns the raw default value.
    pub fn default_value_raw(&self) -> Option<&OsStr> {
        self.default_value.as_deref()
    }

    /// Sets the value used when the flag is provided without an explicit
    /// value.
    ///
    /// A separate following token is not consumed; use `--flag=value`.
    pub fn default_missing_value(mut self, value: impl Into<OsString>) -> Self {
        self.default_missing_value = Some(value.into());
        self
    }

    /// Returns the value used when the flag is provided without an explicit
    /// value.
    pub fn default_missing_value_raw(&self) -> Option<&OsStr> {
        self.default_missing_value.as_deref()
    }

    /// Returns the allowed values.
    pub fn possible_value_list(&self) -> &[String] {
        &self.possible_values
    }

    /// Returns whether the flag takes a value.
    pub fn takes_value(&self) -> bool {
        self.parser.takes_value
    }

    /// Returns whether the flag accepts multiple values.
    pub fn is_multiple(&self) -> bool {
        self.multiple
    }

    /// Returns the configured value delimiter.
    pub fn delimiter(&self) -> Option<char> {
        self.value_delimiter
    }

    /// Returns whether the flag is deprecated.
    pub fn is_deprecated(&self) -> bool {
        self.deprecated.is_some()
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

    /// Sets an environment variable used when the flag is absent from the
    /// command line.
    pub fn env(mut self, name: impl Into<String>) -> Self {
        self.env = Some(name.into());
        self
    }

    /// Returns the environment variable used as a fallback.
    pub fn env_var(&self) -> Option<&str> {
        self.env.as_deref()
    }

    /// Adds arbitrary metadata to this flag.
    pub fn annotation(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.annotations.insert(key.into(), value.into());
        self
    }

    /// Returns the flag's annotations.
    pub fn annotations(&self) -> &BTreeMap<String, String> {
        &self.annotations
    }
}
