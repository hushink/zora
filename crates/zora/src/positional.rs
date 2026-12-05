use std::ops::{RangeFrom, RangeInclusive};

/// A positional argument.
pub struct Positional {
    pub(crate) name: String,
    pub(crate) help: Option<String>,
    pub(crate) min: usize,
    pub(crate) max: Option<usize>,
    pub(crate) possible_values: Vec<String>,
    pub(crate) complete_values: Option<crate::completion::CompleteFn>,
    pub(crate) allow_hyphen_values: bool,
}

impl Positional {
    /// Creates a required positional argument taking exactly one value.
    ///
    /// # Examples
    ///
    /// ```
    /// use zora::Positional;
    ///
    /// let file = Positional::new("file").optional();
    /// assert_eq!(file.name(), "file");
    /// assert!(!file.is_required());
    /// ```
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            help: None,
            min: 1,
            max: Some(1),
            possible_values: Vec::new(),
            complete_values: None,
            allow_hyphen_values: false,
        }
    }

    /// Allows this positional to accept values that start with a hyphen.
    pub fn allow_hyphen_values(mut self) -> Self {
        self.allow_hyphen_values = true;
        self
    }

    /// Returns whether this positional accepts values that start with a hyphen.
    pub fn allows_hyphen_values(&self) -> bool {
        self.allow_hyphen_values
    }

    /// Sets the description shown in help and generated documentation.
    pub fn help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    /// Returns the argument's description.
    pub fn help_text(&self) -> Option<&str> {
        self.help.as_deref()
    }

    /// Sets a callback that supplies dynamic completions for this argument.
    pub fn complete_values<F>(mut self, complete: F) -> Self
    where
        F: for<'a, 'b> Fn(&'b crate::CompletionCtx<'a>) -> crate::CompletionResult + 'static,
    {
        self.complete_values = Some(Box::new(complete));
        self
    }

    /// Restricts the argument to the provided values.
    pub fn possible_values<I, S>(mut self, values: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.possible_values = values.into_iter().map(Into::into).collect();
        self
    }

    /// Returns the argument's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns whether the argument requires at least one value.
    pub fn is_required(&self) -> bool {
        self.min > 0
    }

    /// Returns the minimum number of values.
    pub fn min_values(&self) -> usize {
        self.min
    }

    /// Returns the maximum number of values, if bounded.
    pub fn max_values(&self) -> Option<usize> {
        self.max
    }

    /// Returns the allowed values.
    pub fn possible_value_list(&self) -> &[String] {
        &self.possible_values
    }

    /// Marks the argument as required.
    pub fn required(mut self) -> Self {
        if self.min == 0 {
            self.min = 1;
        }
        self
    }

    /// Marks the argument as optional.
    pub fn optional(mut self) -> Self {
        self.min = 0;
        self
    }

    /// Sets the number of values the argument accepts.
    pub fn num_args(mut self, range: impl Into<NumArgs>) -> Self {
        let args = range.into();
        self.min = args.min;
        self.max = args.max;
        self
    }
}

/// The number of values a positional argument accepts.
#[derive(Debug, Clone, Copy)]
pub struct NumArgs {
    pub(crate) min: usize,
    pub(crate) max: Option<usize>,
}

impl From<RangeFrom<usize>> for NumArgs {
    fn from(range: RangeFrom<usize>) -> Self {
        Self {
            min: range.start,
            max: None,
        }
    }
}

impl From<RangeInclusive<usize>> for NumArgs {
    fn from(range: RangeInclusive<usize>) -> Self {
        let (minimum, maximum) = range.into_inner();
        Self {
            min: minimum,
            max: Some(maximum),
        }
    }
}

impl From<usize> for NumArgs {
    fn from(count: usize) -> Self {
        Self {
            min: count,
            max: Some(count),
        }
    }
}
