use crate::{
    BuildError, ColorChoice, Ctx, Error, ExitCode, Flag, Group, HelpRenderer, HelpSection,
    Invocation, Positional, UsageError, UsageRenderer,
};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::ffi::OsString;
use std::io::Write;

type Action = Box<dyn for<'a, 'b> Fn(&'a Ctx<'b>) -> crate::Result<()>>;
type ArgsValidator = Box<dyn Fn(&[OsString]) -> std::result::Result<(), String>>;
type FlagErrorHandler = Box<dyn for<'a> Fn(&'a Command, Error) -> Error>;

fn flag_long_names(flag: &Flag) -> impl Iterator<Item = &str> {
    std::iter::once(flag.name.as_str()).chain(flag.aliases.iter().map(String::as_str))
}

fn normalized_flag_name(name: &str) -> String {
    name.replace('_', "-")
}

pub(crate) fn name_matches(case_insensitive: bool, candidate: &str, name: &str) -> bool {
    if case_insensitive {
        candidate.eq_ignore_ascii_case(name)
    } else {
        candidate == name
    }
}

pub(crate) fn subcommand_matches(parent: &Command, subcommand: &Command, name: &str) -> bool {
    name_matches(parent.case_insensitive, &subcommand.name, name)
        || subcommand
            .aliases
            .iter()
            .any(|alias| name_matches(parent.case_insensitive, alias, name))
}

pub(crate) fn name_has_prefix(case_insensitive: bool, candidate: &str, prefix: &str) -> bool {
    if case_insensitive {
        candidate
            .to_ascii_lowercase()
            .starts_with(&prefix.to_ascii_lowercase())
    } else {
        candidate.starts_with(prefix)
    }
}

/// A command in a command tree.
///
/// Commands form a tree: each command can have subcommands, flags, and
/// positional arguments.
pub struct Command {
    pub(crate) name: String,
    pub(crate) about: Option<String>,
    pub(crate) long_about: Option<String>,
    pub(crate) examples: Option<String>,
    pub(crate) before_help: Option<String>,
    pub(crate) after_help: Option<String>,
    pub(crate) version: Option<String>,
    pub(crate) version_template: Option<String>,
    pub(crate) bin_name: Option<String>,
    pub(crate) sort_commands: bool,
    pub(crate) sort_flags: bool,
    pub(crate) color: ColorChoice,
    pub(crate) term_width: Option<usize>,
    pub(crate) help_sections: Vec<HelpSection>,
    pub(crate) help_renderer: Option<Box<dyn HelpRenderer>>,
    pub(crate) usage_renderer: Option<Box<dyn UsageRenderer>>,
    pub(crate) help_flag_enabled: bool,
    pub(crate) help_command_enabled: bool,
    pub(crate) completion_command_enabled: bool,
    pub(crate) completion_command_hidden: bool,
    pub(crate) no_desc_flag_enabled: bool,
    pub(crate) version_flag_enabled: bool,
    pub(crate) suggestions: bool,
    pub(crate) suggestions_min_distance: usize,
    pub(crate) prefix_matching: bool,
    pub(crate) case_insensitive: bool,
    pub(crate) traverse_children: bool,
    pub(crate) normalize_flag_names: bool,
    pub(crate) silence_errors: bool,
    pub(crate) silence_usage: bool,
    pub(crate) error_prefix: String,
    pub(crate) disable_flag_parsing: bool,
    pub(crate) allow_unknown_flags: bool,
    pub(crate) ignore_unknown_flags: bool,
    pub(crate) allow_external_subcommands: bool,
    pub(crate) aliases: Vec<String>,
    pub(crate) hidden: bool,
    pub(crate) deprecated: Option<String>,
    pub(crate) suggest_for: Vec<String>,
    pub(crate) subcommands: Vec<Command>,
    pub(crate) default_subcommand: Option<String>,
    pub(crate) flags: Vec<Flag>,
    pub(crate) persistent_flags: Vec<Flag>,
    pub(crate) positionals: Vec<Positional>,
    pub(crate) args_validator: Option<ArgsValidator>,
    pub(crate) complete_children: Option<crate::completion::CompleteFn>,
    pub(crate) required_together: Vec<Vec<String>>,
    pub(crate) one_required: Vec<Vec<String>>,
    pub(crate) mutually_exclusive: Vec<Vec<String>>,
    pub(crate) groups: Vec<Group>,
    pub(crate) group_id: Option<String>,
    pub(crate) flag_groups: Vec<Group>,
    pub(crate) annotations: BTreeMap<String, String>,
    pub(crate) flag_error_handler: Option<FlagErrorHandler>,
    pub(crate) duplicate_handler: bool,
    pub(crate) action: Option<Action>,
    pub(crate) persistent_pre_run: Option<Action>,
    pub(crate) pre_run: Option<Action>,
    pub(crate) post_run: Option<Action>,
    pub(crate) persistent_post_run: Option<Action>,
    #[cfg(feature = "async")]
    pub(crate) async_action: Option<crate::asynch::AsyncAction>,
    #[cfg(feature = "async")]
    pub(crate) async_persistent_pre_run: Option<crate::asynch::AsyncAction>,
    #[cfg(feature = "async")]
    pub(crate) async_pre_run: Option<crate::asynch::AsyncAction>,
    #[cfg(feature = "async")]
    pub(crate) async_post_run: Option<crate::asynch::AsyncAction>,
    #[cfg(feature = "async")]
    pub(crate) async_persistent_post_run: Option<crate::asynch::AsyncAction>,
}

impl Command {
    /// Returns the command name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the short description shown in command lists.
    pub fn about_text(&self) -> Option<&str> {
        self.about.as_deref()
    }

    /// Returns the long description shown in help headers.
    pub fn long_about_text(&self) -> Option<&str> {
        self.long_about.as_deref()
    }

    /// Returns the command's version string.
    pub fn version_text(&self) -> Option<&str> {
        self.version.as_deref()
    }

    /// Returns the command aliases.
    pub fn aliases(&self) -> &[String] {
        &self.aliases
    }

    /// Returns the example invocations.
    pub fn examples(&self) -> Option<&str> {
        self.examples.as_deref()
    }

    /// Returns whether the command is hidden from help and completion.
    pub fn is_hidden(&self) -> bool {
        self.hidden
    }

    /// Returns whether the command is deprecated.
    pub fn is_deprecated(&self) -> bool {
        self.deprecated.is_some()
    }

    /// Returns this command's subcommands in declaration order.
    pub fn subcommands(&self) -> &[Command] {
        &self.subcommands
    }

    /// Returns the command's flags, including persistent flags.
    pub fn flags(&self) -> impl Iterator<Item = &Flag> {
        self.flags.iter().chain(self.persistent_flags.iter())
    }

    /// Returns this command's persistent flags, which descendants inherit.
    pub fn persistent_flags(&self) -> &[Flag] {
        &self.persistent_flags
    }

    /// Returns the command's positional arguments in declaration order.
    pub fn positionals(&self) -> &[Positional] {
        &self.positionals
    }

    /// Finds a subcommand by name or alias.
    pub fn find_subcommand(&self, name: &str) -> Option<&Command> {
        self.subcommands
            .iter()
            .find(|command| subcommand_matches(self, command, name))
    }

    /// Creates a new command with the given name.
    ///
    /// # Examples
    ///
    /// ```
    /// use zora::Command;
    ///
    /// let command = Command::new("app").about("Demo application");
    /// assert_eq!(command.name(), "app");
    /// ```
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            about: None,
            long_about: None,
            examples: None,
            before_help: None,
            after_help: None,
            version: None,
            version_template: None,
            bin_name: None,
            sort_commands: true,
            sort_flags: false,
            color: ColorChoice::Auto,
            term_width: None,
            help_sections: vec![
                HelpSection::Usage,
                HelpSection::Arguments,
                HelpSection::Aliases,
                HelpSection::Examples,
                HelpSection::Commands,
                HelpSection::Flags,
                HelpSection::GlobalFlags,
            ],
            help_renderer: None,
            usage_renderer: None,
            help_flag_enabled: true,
            help_command_enabled: true,
            completion_command_enabled: true,
            completion_command_hidden: false,
            no_desc_flag_enabled: true,
            version_flag_enabled: true,
            suggestions: true,
            suggestions_min_distance: 2,
            prefix_matching: false,
            case_insensitive: false,
            traverse_children: false,
            normalize_flag_names: false,
            silence_errors: false,
            silence_usage: false,
            error_prefix: "error:".to_owned(),
            disable_flag_parsing: false,
            allow_unknown_flags: false,
            ignore_unknown_flags: false,
            allow_external_subcommands: false,
            aliases: Vec::new(),
            hidden: false,
            deprecated: None,
            suggest_for: Vec::new(),
            subcommands: Vec::new(),
            default_subcommand: None,
            flags: Vec::new(),
            persistent_flags: Vec::new(),
            positionals: Vec::new(),
            args_validator: None,
            complete_children: None,
            required_together: Vec::new(),
            one_required: Vec::new(),
            mutually_exclusive: Vec::new(),
            groups: Vec::new(),
            group_id: None,
            flag_groups: Vec::new(),
            annotations: BTreeMap::new(),
            flag_error_handler: None,
            duplicate_handler: false,
            action: None,
            persistent_pre_run: None,
            pre_run: None,
            post_run: None,
            persistent_post_run: None,
            #[cfg(feature = "async")]
            async_action: None,
            #[cfg(feature = "async")]
            async_persistent_pre_run: None,
            #[cfg(feature = "async")]
            async_pre_run: None,
            #[cfg(feature = "async")]
            async_post_run: None,
            #[cfg(feature = "async")]
            async_persistent_post_run: None,
        }
    }

    /// Sets the one-line description shown in command lists.
    pub fn about(mut self, about: impl Into<String>) -> Self {
        self.about = Some(about.into());
        self
    }

    /// Sets the longer description shown at the top of this command's help.
    pub fn long_about(mut self, about: impl Into<String>) -> Self {
        self.long_about = Some(about.into());
        self
    }

    /// Sets example invocations rendered in a dedicated help section.
    pub fn example(mut self, examples: impl Into<String>) -> Self {
        self.examples = Some(examples.into());
        self
    }

    /// Sets raw text rendered before the help sections.
    pub fn before_help(mut self, text: impl Into<String>) -> Self {
        self.before_help = Some(text.into());
        self
    }

    /// Sets raw text rendered after the help sections.
    pub fn after_help(mut self, text: impl Into<String>) -> Self {
        self.after_help = Some(text.into());
        self
    }

    /// Enables or disables alphabetical sorting of subcommands in help.
    pub fn sort_commands(mut self, sort: bool) -> Self {
        self.sort_commands = sort;
        self
    }

    /// Enables or disables alphabetical sorting of flags in help.
    pub fn sort_flags(mut self, sort: bool) -> Self {
        self.sort_flags = sort;
        self
    }

    /// Sets when help output should emit ANSI colors.
    pub fn color_choice(mut self, choice: ColorChoice) -> Self {
        self.color = choice;
        self
    }

    /// Overrides the terminal width used for help layout.
    pub fn term_width(mut self, width: usize) -> Self {
        self.term_width = Some(width);
        self
    }

    /// Sets which help sections are rendered, in order.
    pub fn help_sections<I>(mut self, sections: I) -> Self
    where
        I: IntoIterator<Item = HelpSection>,
    {
        self.help_sections = sections.into_iter().collect();
        self
    }

    /// Sets a custom help renderer for this command and its descendants.
    pub fn help_renderer(mut self, renderer: impl HelpRenderer + 'static) -> Self {
        self.help_renderer = Some(Box::new(renderer));
        self
    }

    /// Sets a custom usage renderer for this command and its descendants.
    pub fn usage_renderer(mut self, renderer: impl UsageRenderer + 'static) -> Self {
        self.usage_renderer = Some(Box::new(renderer));
        self
    }

    /// Disables the built-in `--help`/`-h` flag.
    pub fn disable_help_flag(mut self) -> Self {
        self.help_flag_enabled = false;
        self
    }

    /// Disables the built-in `help` subcommand.
    pub fn disable_help_command(mut self) -> Self {
        self.help_command_enabled = false;
        self
    }

    /// Disables the built-in `completion` subcommand.
    pub fn disable_completion_command(mut self) -> Self {
        self.completion_command_enabled = false;
        self
    }

    /// Hides the built-in `completion` subcommand from help and completion
    /// suggestions while keeping it invokable.
    pub fn hide_completion_command(mut self) -> Self {
        self.completion_command_hidden = true;
        self
    }

    /// Disables the `--no-descriptions` flag on the built-in `completion`
    /// subcommand.
    pub fn disable_no_desc_flag(mut self) -> Self {
        self.no_desc_flag_enabled = false;
        self
    }

    /// Sets a handler that can rewrite errors raised while parsing flags.
    ///
    /// The handler receives the active command and the error. Errors that are
    /// not produced while parsing or validating flags are left unchanged.
    pub fn flag_error_handler<F>(mut self, handler: F) -> Self
    where
        F: for<'a> Fn(&'a Command, Error) -> Error + 'static,
    {
        if self.flag_error_handler.is_some() {
            self.duplicate_handler = true;
        }
        self.flag_error_handler = Some(Box::new(handler));
        self
    }

    /// Disables the built-in `--version`/`-V` flag.
    pub fn disable_version_flag(mut self) -> Self {
        self.version_flag_enabled = false;
        self
    }

    /// Sets the version reported by `--version` and `-V` on this command.
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.version = Some(version.into());
        self
    }

    /// Sets the template used for version output.
    ///
    /// `{name}` is replaced with the command's display name and `{version}`
    /// with its version.
    pub fn version_template(mut self, template: impl Into<String>) -> Self {
        self.version_template = Some(template.into());
        self
    }

    /// Sets the display name used in usage, version, and completion output.
    pub fn bin_name(mut self, name: impl Into<String>) -> Self {
        self.bin_name = Some(name.into());
        self
    }

    /// Disables did-you-mean suggestions.
    pub fn disable_suggestions(mut self) -> Self {
        self.suggestions = false;
        self
    }

    /// Suppresses all error and usage output from the built-in runners.
    ///
    /// Error handling still determines the returned exit code.
    pub fn silence_errors(mut self) -> Self {
        self.silence_errors = true;
        self
    }

    /// Suppresses the usage line appended to usage and build errors.
    pub fn silence_usage(mut self) -> Self {
        self.silence_usage = true;
        self
    }

    /// Sets the prefix used for error messages.
    pub fn error_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.error_prefix = prefix.into();
        self
    }

    /// Returns the error message prefix.
    pub fn error_prefix_text(&self) -> &str {
        &self.error_prefix
    }

    /// Stops parsing flags and subcommands once this command is selected.
    ///
    /// Every remaining token, including `--`, is collected as a positional
    /// argument. Declare a variadic positional to accept arbitrary arguments.
    pub fn disable_flag_parsing(mut self) -> Self {
        self.disable_flag_parsing = true;
        self
    }

    /// Collects unknown flags as positional arguments instead of rejecting
    /// them.
    ///
    /// Known flags still parse normally. Unknown flags do not consume a
    /// following value, and a short cluster containing an unknown shorthand is
    /// passed through as one positional token.
    pub fn allow_unknown_flags(mut self) -> Self {
        self.allow_unknown_flags = true;
        self
    }

    /// Ignores unknown flags instead of rejecting them.
    ///
    /// Known flags still parse normally. Unknown flags do not consume a
    /// following value, and a short cluster containing an unknown shorthand is
    /// ignored as a whole.
    pub fn ignore_unknown_flags(mut self) -> Self {
        self.ignore_unknown_flags = true;
        self
    }

    /// Captures unknown subcommands and their remaining arguments for
    /// passthrough.
    ///
    /// The external subcommand name and raw arguments are available through
    /// [`crate::Matches::external_subcommand`].
    pub fn allow_external_subcommands(mut self) -> Self {
        self.allow_external_subcommands = true;
        self
    }

    /// Sets the maximum edit distance for did-you-mean suggestions.
    pub fn suggestions_min_distance(mut self, distance: usize) -> Self {
        self.suggestions_min_distance = distance;
        self
    }

    /// Enables unique-prefix matching for subcommand names.
    pub fn enable_prefix_matching(mut self) -> Self {
        self.prefix_matching = true;
        self
    }

    /// Enables case-insensitive matching for subcommand names and aliases.
    pub fn enable_case_insensitive(mut self) -> Self {
        self.case_insensitive = true;
        self
    }

    /// Makes this command's local flags available while parsing descendants.
    ///
    /// Persistent flags are inherited regardless of this setting.
    pub fn traverse_children(mut self) -> Self {
        self.traverse_children = true;
        self
    }

    /// Treats underscores and hyphens as equivalent in long flag names and
    /// aliases.
    pub fn enable_flag_normalization(mut self) -> Self {
        self.normalize_flag_names = true;
        self
    }

    /// Adds an alias accepted in place of the command name.
    pub fn alias(mut self, alias: impl Into<String>) -> Self {
        self.aliases.push(alias.into());
        self
    }

    /// Hides the command from help and completion output.
    pub fn hidden(mut self) -> Self {
        self.hidden = true;
        self
    }

    /// Marks the command as deprecated with an explanatory message.
    pub fn deprecated(mut self, message: impl Into<String>) -> Self {
        self.deprecated = Some(message.into());
        self
    }

    /// Declares an explicit misspelling that should suggest this command.
    pub fn suggest_for(mut self, name: impl Into<String>) -> Self {
        self.suggest_for.push(name.into());
        self
    }

    #[cfg(feature = "async")]
    pub(crate) fn is_runnable(&self) -> bool {
        self.action.is_some() || self.async_action.is_some()
    }

    #[cfg(not(feature = "async"))]
    pub(crate) fn is_runnable(&self) -> bool {
        self.action.is_some()
    }

    /// Sets the handler executed when this command is invoked.
    pub fn action<F>(mut self, action: F) -> Self
    where
        F: for<'a, 'b> Fn(&'a Ctx<'b>) -> crate::Result<()> + 'static,
    {
        if self.action.is_some() {
            self.duplicate_handler = true;
        }
        self.action = Some(Box::new(action));
        self
    }

    /// Sets a hook that runs before descendant commands' own pre-run hooks.
    pub fn persistent_pre_run<F>(mut self, hook: F) -> Self
    where
        F: for<'a, 'b> Fn(&'a Ctx<'b>) -> crate::Result<()> + 'static,
    {
        if self.persistent_pre_run.is_some() {
            self.duplicate_handler = true;
        }
        self.persistent_pre_run = Some(Box::new(hook));
        self
    }

    /// Sets a hook that runs before this command's action.
    pub fn pre_run<F>(mut self, hook: F) -> Self
    where
        F: for<'a, 'b> Fn(&'a Ctx<'b>) -> crate::Result<()> + 'static,
    {
        if self.pre_run.is_some() {
            self.duplicate_handler = true;
        }
        self.pre_run = Some(Box::new(hook));
        self
    }

    /// Sets a hook that runs after this command's action.
    pub fn post_run<F>(mut self, hook: F) -> Self
    where
        F: for<'a, 'b> Fn(&'a Ctx<'b>) -> crate::Result<()> + 'static,
    {
        if self.post_run.is_some() {
            self.duplicate_handler = true;
        }
        self.post_run = Some(Box::new(hook));
        self
    }

    /// Sets a hook that runs after descendant commands' own post-run hooks.
    pub fn persistent_post_run<F>(mut self, hook: F) -> Self
    where
        F: for<'a, 'b> Fn(&'a Ctx<'b>) -> crate::Result<()> + 'static,
    {
        if self.persistent_post_run.is_some() {
            self.duplicate_handler = true;
        }
        self.persistent_post_run = Some(Box::new(hook));
        self
    }

    /// Sets an async handler executed when this command is invoked.
    #[cfg(feature = "async")]
    pub fn action_async<F>(mut self, action: F) -> Self
    where
        F: for<'a> Fn(&'a Ctx<'a>) -> crate::asynch::BoxFuture<'a, crate::Result<()>>
            + Send
            + Sync
            + 'static,
    {
        if self.async_action.is_some() {
            self.duplicate_handler = true;
        }
        self.async_action = Some(Box::new(action));
        self
    }

    /// Sets an async hook that runs before descendant commands' own pre-run
    /// hooks.
    #[cfg(feature = "async")]
    pub fn persistent_pre_run_async<F>(mut self, hook: F) -> Self
    where
        F: for<'a> Fn(&'a Ctx<'a>) -> crate::asynch::BoxFuture<'a, crate::Result<()>>
            + Send
            + Sync
            + 'static,
    {
        if self.async_persistent_pre_run.is_some() {
            self.duplicate_handler = true;
        }
        self.async_persistent_pre_run = Some(Box::new(hook));
        self
    }

    /// Sets an async hook that runs before this command's action.
    #[cfg(feature = "async")]
    pub fn pre_run_async<F>(mut self, hook: F) -> Self
    where
        F: for<'a> Fn(&'a Ctx<'a>) -> crate::asynch::BoxFuture<'a, crate::Result<()>>
            + Send
            + Sync
            + 'static,
    {
        if self.async_pre_run.is_some() {
            self.duplicate_handler = true;
        }
        self.async_pre_run = Some(Box::new(hook));
        self
    }

    /// Sets an async hook that runs after this command's action.
    #[cfg(feature = "async")]
    pub fn post_run_async<F>(mut self, hook: F) -> Self
    where
        F: for<'a> Fn(&'a Ctx<'a>) -> crate::asynch::BoxFuture<'a, crate::Result<()>>
            + Send
            + Sync
            + 'static,
    {
        if self.async_post_run.is_some() {
            self.duplicate_handler = true;
        }
        self.async_post_run = Some(Box::new(hook));
        self
    }

    /// Sets an async hook that runs after descendant commands' own post-run
    /// hooks.
    #[cfg(feature = "async")]
    pub fn persistent_post_run_async<F>(mut self, hook: F) -> Self
    where
        F: for<'a> Fn(&'a Ctx<'a>) -> crate::asynch::BoxFuture<'a, crate::Result<()>>
            + Send
            + Sync
            + 'static,
    {
        if self.async_persistent_post_run.is_some() {
            self.duplicate_handler = true;
        }
        self.async_persistent_post_run = Some(Box::new(hook));
        self
    }

    /// Executes a parsed invocation.
    ///
    /// Runs the persistent pre-run hooks from the root command to the target
    /// command, the target's pre-run hook, its action, its post-run hook, and
    /// then the persistent post-run hooks back to the root command.
    pub fn execute(&self, invocation: Invocation) -> std::result::Result<ExitCode, Error> {
        let io = crate::context::Io::process();
        self.execute_with_io(invocation, &io)
    }

    pub(crate) fn execute_with_io(
        &self,
        invocation: Invocation,
        io: &crate::context::Io,
    ) -> std::result::Result<ExitCode, Error> {
        for warning in invocation.warnings() {
            let mut err = io.err();
            let _ = writeln!(err, "{warning}");
        }

        let Some(commands) = self.command_path(invocation.path()) else {
            return Err(Error::Usage(UsageError::new("unknown command path")));
        };

        #[cfg(feature = "async")]
        if commands.iter().any(|command| command.has_async()) {
            return Err(Error::Runtime(crate::RuntimeError::new(
                "this command requires an async runner",
            )));
        }

        let Some(target) = commands.last().copied() else {
            return Err(Error::Usage(UsageError::new("unknown command path")));
        };

        let context = Ctx::new(invocation.path(), invocation.matches(), io);

        for command in &commands {
            if let Some(hook) = &command.persistent_pre_run {
                hook(&context)?;
            }
        }

        if let Some(hook) = &target.pre_run {
            hook(&context)?;
        }
        let Some(action) = &target.action else {
            return Err(Error::Usage(UsageError::new("command is not runnable")));
        };
        action(&context)?;
        if let Some(hook) = &target.post_run {
            hook(&context)?;
        }

        for command in commands.iter().rev() {
            if let Some(hook) = &command.persistent_post_run {
                hook(&context)?;
            }
        }

        Ok(ExitCode::SUCCESS)
    }

    /// Resolves a command path, returning each command from this command to the
    /// target command in order.
    pub fn command_path<'a>(&'a self, path: &[String]) -> Option<Vec<&'a Command>> {
        let first = path.first()?;
        if !name_matches(self.case_insensitive, &self.name, first) {
            return None;
        }

        let mut commands = vec![self];
        let mut current = self;
        for name in &path[1..] {
            let next = current
                .subcommands
                .iter()
                .find(|command| subcommand_matches(current, command, name))?;
            commands.push(next);
            current = next;
        }
        Some(commands)
    }

    /// Adds a subcommand.
    pub fn subcommand(mut self, command: Command) -> Self {
        self.subcommands.push(command);
        self
    }

    /// Runs the named subcommand when this command receives no arguments.
    pub fn default_subcommand(mut self, name: impl Into<String>) -> Self {
        self.default_subcommand = Some(name.into());
        self
    }

    /// Adds a subcommand to an existing mutable command.
    pub fn add_subcommand(&mut self, command: Command) -> &mut Self {
        self.subcommands.push(command);
        self
    }

    /// Replaces a direct subcommand with a configured version.
    ///
    /// The subcommand is matched by name or alias. If no subcommand matches,
    /// the command is returned unchanged.
    pub fn configure_subcommand<F>(mut self, name: &str, configure: F) -> Self
    where
        F: FnOnce(Command) -> Command,
    {
        let case_insensitive = self.case_insensitive;
        let Some(index) = self.subcommands.iter().position(|command| {
            name_matches(case_insensitive, &command.name, name)
                || command
                    .aliases
                    .iter()
                    .any(|alias| name_matches(case_insensitive, alias, name))
        }) else {
            return self;
        };

        let subcommand = self.subcommands.remove(index);
        self.subcommands.insert(index, configure(subcommand));
        self
    }

    /// Adds a flag to an existing mutable command.
    pub fn add_flag(&mut self, flag: Flag) -> &mut Self {
        self.flags.push(flag);
        self
    }

    /// Adds a persistent flag to an existing mutable command.
    pub fn add_persistent_flag(&mut self, flag: Flag) -> &mut Self {
        self.persistent_flags.push(flag);
        self
    }

    /// Adds a positional argument to an existing mutable command.
    pub fn add_positional(&mut self, positional: Positional) -> &mut Self {
        self.positionals.push(positional);
        self
    }

    /// Registers a heading group for this command's subcommands.
    pub fn group(mut self, group: Group) -> Self {
        self.groups.push(group);
        self
    }

    /// Assigns this command to the group with the given identifier.
    pub fn in_group(mut self, id: impl Into<String>) -> Self {
        self.group_id = Some(id.into());
        self
    }

    /// Adds a heading group for flags in help output.
    pub fn flag_group(mut self, group: Group) -> Self {
        self.flag_groups.push(group);
        self
    }

    /// Returns the flag help groups.
    pub fn flag_groups(&self) -> &[Group] {
        &self.flag_groups
    }

    /// Adds arbitrary metadata to this command.
    pub fn annotation(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.annotations.insert(key.into(), value.into());
        self
    }

    /// Returns the command's annotations.
    pub fn annotations(&self) -> &BTreeMap<String, String> {
        &self.annotations
    }

    /// Adds a flag local to this command.
    pub fn flag(mut self, flag: Flag) -> Self {
        self.flags.push(flag);
        self
    }

    /// Adds a flag inherited by all descendant commands.
    pub fn persistent_flag(mut self, flag: Flag) -> Self {
        self.persistent_flags.push(flag);
        self
    }

    /// Adds a positional argument.
    pub fn positional(mut self, positional: Positional) -> Self {
        self.positionals.push(positional);
        self
    }

    /// Sets a custom validator for positional arguments.
    ///
    /// When set, the validator takes precedence over the declarative
    /// positional arity checks.
    pub fn args_validator<F>(mut self, validator: F) -> Self
    where
        F: Fn(&[OsString]) -> std::result::Result<(), String> + 'static,
    {
        self.args_validator = Some(Box::new(validator));
        self
    }

    /// Requires the named flags to be provided together.
    pub fn required_together<I, S>(mut self, names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.required_together
            .push(names.into_iter().map(Into::into).collect());
        self
    }

    /// Requires at least one of the named flags to be provided.
    pub fn one_required<I, S>(mut self, names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.one_required
            .push(names.into_iter().map(Into::into).collect());
        self
    }

    /// Rejects providing more than one of the named flags.
    pub fn mutually_exclusive<I, S>(mut self, names: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.mutually_exclusive
            .push(names.into_iter().map(Into::into).collect());
        self
    }

    /// Sets a callback that supplies dynamic subcommand completions.
    pub fn complete_children<F>(mut self, complete: F) -> Self
    where
        F: for<'a, 'b> Fn(&'b crate::CompletionCtx<'a>) -> crate::CompletionResult + 'static,
    {
        self.complete_children = Some(Box::new(complete));
        self
    }

    /// Validates the whole command tree.
    pub fn validate(&self) -> Result<(), BuildError> {
        self.validate_at(&mut Vec::new(), &[])
    }

    fn validate_at(&self, path: &mut Vec<String>, inherited: &[&Flag]) -> Result<(), BuildError> {
        path.push(self.name.clone());
        let result = self.validate_self(path.as_slice(), inherited);
        if result.is_err() {
            path.pop();
            return result;
        }

        let mut child_inherited: Vec<&Flag> = inherited.to_vec();
        child_inherited.extend(self.persistent_flags.iter());
        for subcommand in &self.subcommands {
            if let Err(error) = subcommand.validate_at(path, &child_inherited) {
                path.pop();
                return Err(error);
            }
        }

        path.pop();
        Ok(())
    }

    fn validate_self(&self, path: &[String], inherited: &[&Flag]) -> Result<(), BuildError> {
        if self.allow_unknown_flags && self.ignore_unknown_flags {
            return Err(BuildError::new(
                path,
                "allow_unknown_flags and ignore_unknown_flags cannot be used together",
            ));
        }
        self.validate_name_and_subcommands(path)?;
        self.validate_flags(path, inherited)?;
        self.validate_flag_overrides(path, inherited)?;
        self.validate_flag_groups(path)?;
        self.validate_flag_constraints(path, inherited)?;
        self.validate_positionals(path)?;
        self.validate_handlers(path)
    }

    fn validate_name_and_subcommands(&self, path: &[String]) -> Result<(), BuildError> {
        if self.name.is_empty() {
            return Err(BuildError::new(path, "command name cannot be empty"));
        }
        if self
            .name
            .chars()
            .any(|character| character == '/' || character == '\\')
        {
            return Err(BuildError::new(
                path,
                format!(
                    "command name '{}' cannot contain path separators",
                    self.name
                ),
            ));
        }
        if self.name == "." || self.name == ".." {
            return Err(BuildError::new(path, "command name cannot be '.' or '..'"));
        }

        let mut seen_aliases = HashSet::new();
        for alias in &self.aliases {
            if alias.is_empty() {
                return Err(BuildError::new(path, "command alias cannot be empty"));
            }
            if !seen_aliases.insert(alias.as_str()) {
                return Err(BuildError::new(
                    path,
                    format!("duplicate command alias '{alias}'"),
                ));
            }
        }

        let mut group_ids = HashSet::new();
        for group in &self.groups {
            if group.id.is_empty() {
                return Err(BuildError::new(path, "command group id cannot be empty"));
            }
            if group.heading.is_empty() {
                return Err(BuildError::new(
                    path,
                    format!("command group '{}' has an empty heading", group.id),
                ));
            }
            if !group_ids.insert(group.id.as_str()) {
                return Err(BuildError::new(
                    path,
                    format!("duplicate command group '{}'", group.id),
                ));
            }
        }

        if let Some(default) = &self.default_subcommand
            && !self
                .subcommands
                .iter()
                .any(|subcommand| subcommand_matches(self, subcommand, default))
        {
            return Err(BuildError::new(
                path,
                format!("default subcommand '{default}' does not exist"),
            ));
        }

        let mut seen: HashSet<String> = HashSet::new();
        let normalize = |name: &str| {
            if self.case_insensitive {
                name.to_ascii_lowercase()
            } else {
                name.to_owned()
            }
        };
        for subcommand in &self.subcommands {
            if subcommand.name.starts_with("__") {
                return Err(BuildError::new(
                    path,
                    format!("subcommand name '{}' is reserved", subcommand.name),
                ));
            }
            if !seen.insert(normalize(&subcommand.name)) {
                return Err(BuildError::new(
                    path,
                    format!("duplicate subcommand '{}'", subcommand.name),
                ));
            }
            for alias in &subcommand.aliases {
                if !seen.insert(normalize(alias)) {
                    return Err(BuildError::new(
                        path,
                        format!("alias '{alias}' conflicts with an existing command name or alias"),
                    ));
                }
            }
            if let Some(group_id) = &subcommand.group_id
                && !group_ids.contains(group_id.as_str())
            {
                return Err(BuildError::new(
                    path,
                    format!(
                        "command '{}' belongs to unknown group '{}'",
                        subcommand.name, group_id
                    ),
                ));
            }
        }

        Ok(())
    }

    fn validate_flags(&self, path: &[String], inherited: &[&Flag]) -> Result<(), BuildError> {
        let mut seen_long = HashSet::new();
        let mut seen_normalized: HashSet<String> = HashSet::new();
        let mut seen_short = HashSet::new();
        for flag in self.flags.iter().chain(self.persistent_flags.iter()) {
            if flag.name.is_empty() {
                return Err(BuildError::new(path, "flag name cannot be empty"));
            }
            if flag.name.contains('=') {
                return Err(BuildError::new(
                    path,
                    format!("flag name '{}' cannot contain '='", flag.name),
                ));
            }
            if flag.name.chars().any(char::is_whitespace) {
                return Err(BuildError::new(
                    path,
                    format!("flag name '{}' cannot contain whitespace", flag.name),
                ));
            }
            if self.help_flag_enabled && flag.name == "help" {
                return Err(BuildError::new(
                    path,
                    "flag '--help' conflicts with the built-in help flag",
                ));
            }
            if self.version.is_some() && self.version_flag_enabled && flag.name == "version" {
                return Err(BuildError::new(
                    path,
                    "flag '--version' conflicts with the built-in version flag",
                ));
            }
            if flag.require_equals && !flag.parser.takes_value {
                return Err(BuildError::new(
                    path,
                    format!(
                        "flag '--{}' sets require_equals but does not take a value",
                        flag.name
                    ),
                ));
            }
            if !seen_long.insert(flag.name.as_str()) {
                return Err(BuildError::new(
                    path,
                    format!("duplicate flag '--{}'", flag.name),
                ));
            }
            if self.normalize_flag_names
                && !seen_normalized.insert(normalized_flag_name(&flag.name))
            {
                return Err(BuildError::new(
                    path,
                    format!(
                        "flag '--{}' conflicts with another flag after name normalization",
                        flag.name
                    ),
                ));
            }
            for alias in &flag.aliases {
                if alias.is_empty() {
                    return Err(BuildError::new(path, "flag alias cannot be empty"));
                }
                if alias.contains('=') {
                    return Err(BuildError::new(
                        path,
                        format!("flag alias '{alias}' cannot contain '='"),
                    ));
                }
                if alias.chars().any(char::is_whitespace) {
                    return Err(BuildError::new(
                        path,
                        format!("flag alias '{alias}' cannot contain whitespace"),
                    ));
                }
                if self.help_flag_enabled && alias == "help" {
                    return Err(BuildError::new(
                        path,
                        "flag alias '--help' conflicts with the built-in help flag",
                    ));
                }
                if self.version.is_some() && self.version_flag_enabled && alias == "version" {
                    return Err(BuildError::new(
                        path,
                        "flag alias '--version' conflicts with the built-in version flag",
                    ));
                }
                if !seen_long.insert(alias.as_str()) {
                    return Err(BuildError::new(path, format!("duplicate flag '--{alias}'")));
                }
                if self.normalize_flag_names && !seen_normalized.insert(normalized_flag_name(alias))
                {
                    return Err(BuildError::new(
                        path,
                        format!(
                            "flag alias '--{alias}' conflicts with another flag after name normalization"
                        ),
                    ));
                }
            }
            if let Some(short) = flag.short
                && !seen_short.insert(short)
            {
                return Err(BuildError::new(
                    path,
                    format!("duplicate shorthand flag '-{short}'"),
                ));
            }
            if flag.required && flag.default_value.is_some() {
                return Err(BuildError::new(
                    path,
                    format!(
                        "required flag '--{}' cannot have a default value",
                        flag.name
                    ),
                ));
            }
            if let Some(default) = &flag.default_value
                && (flag.parser.parse)(default).is_err()
            {
                return Err(BuildError::new(
                    path,
                    format!("invalid default value for '--{}'", flag.name),
                ));
            }
            if let Some(default) = &flag.default_value
                && !flag.possible_values.is_empty()
                && !flag
                    .possible_values
                    .iter()
                    .any(|allowed| allowed.as_str() == &*default.to_string_lossy())
            {
                return Err(BuildError::new(
                    path,
                    format!(
                        "default value for '--{}' is not one of the possible values",
                        flag.name
                    ),
                ));
            }
            if let Some(missing) = &flag.default_missing_value {
                if !flag.parser.takes_value {
                    return Err(BuildError::new(
                        path,
                        format!(
                            "flag '--{}' cannot have a default missing value because it does not take a value",
                            flag.name
                        ),
                    ));
                }
                if (flag.parser.parse)(missing).is_err() {
                    return Err(BuildError::new(
                        path,
                        format!("invalid default missing value for '--{}'", flag.name),
                    ));
                }
                if !flag.possible_values.is_empty()
                    && !flag
                        .possible_values
                        .iter()
                        .any(|allowed| allowed.as_str() == &*missing.to_string_lossy())
                {
                    return Err(BuildError::new(
                        path,
                        format!(
                            "default missing value for '--{}' is not one of the possible values",
                            flag.name
                        ),
                    ));
                }
            }
            for inherited_flag in inherited {
                if flag_long_names(flag).any(|name| {
                    flag_long_names(inherited_flag).any(|inherited_name| {
                        inherited_name == name
                            || (self.normalize_flag_names
                                && normalized_flag_name(name)
                                    == normalized_flag_name(inherited_name))
                    })
                }) {
                    return Err(BuildError::new(
                        path,
                        format!(
                            "flag '--{}' conflicts with an inherited persistent flag",
                            flag.name
                        ),
                    ));
                }
                if let (Some(short), Some(inherited_short)) = (flag.short, inherited_flag.short)
                    && short == inherited_short
                {
                    return Err(BuildError::new(
                        path,
                        format!(
                            "shorthand flag '-{short}' conflicts with an inherited persistent flag"
                        ),
                    ));
                }
            }
        }

        Ok(())
    }

    fn validate_flag_overrides(
        &self,
        path: &[String],
        inherited: &[&Flag],
    ) -> Result<(), BuildError> {
        let mut known: HashMap<String, &str> = HashMap::new();
        for flag in self
            .flags
            .iter()
            .chain(self.persistent_flags.iter())
            .chain(inherited.iter().copied())
        {
            for name in flag_long_names(flag) {
                known.insert(name.to_owned(), flag.name.as_str());
                if self.normalize_flag_names {
                    known.insert(normalized_flag_name(name), flag.name.as_str());
                }
            }
        }

        for flag in self.flags.iter().chain(self.persistent_flags.iter()) {
            let mut seen = HashSet::new();
            for target in &flag.overrides {
                if target.is_empty() {
                    return Err(BuildError::new(
                        path,
                        format!("flag '--{}' has an empty override target", flag.name),
                    ));
                }
                let lookup = if self.normalize_flag_names {
                    normalized_flag_name(target)
                } else {
                    target.clone()
                };
                let Some(canonical) = known.get(lookup.as_str()).copied() else {
                    return Err(BuildError::new(
                        path,
                        format!("flag '--{}' overrides unknown flag '--{target}'", flag.name),
                    ));
                };
                if canonical == flag.name {
                    return Err(BuildError::new(
                        path,
                        format!("flag '--{}' cannot override itself", flag.name),
                    ));
                }
                if !seen.insert(canonical) {
                    return Err(BuildError::new(
                        path,
                        format!("flag '--{}' repeats override '--{target}'", flag.name),
                    ));
                }
            }
        }
        Ok(())
    }

    fn validate_flag_groups(&self, path: &[String]) -> Result<(), BuildError> {
        let mut ids = HashSet::new();
        for group in &self.flag_groups {
            if group.id.is_empty() {
                return Err(BuildError::new(path, "flag group id cannot be empty"));
            }
            if group.heading.is_empty() {
                return Err(BuildError::new(
                    path,
                    format!("flag group '{}' heading cannot be empty", group.id),
                ));
            }
            if !ids.insert(group.id.as_str()) {
                return Err(BuildError::new(
                    path,
                    format!("duplicate flag group '{}'", group.id),
                ));
            }
        }
        for flag in self.flags.iter().chain(self.persistent_flags.iter()) {
            if let Some(group_id) = &flag.help_group
                && !ids.contains(group_id.as_str())
            {
                return Err(BuildError::new(
                    path,
                    format!(
                        "flag '--{}' references unknown flag group '{}'",
                        flag.name, group_id
                    ),
                ));
            }
        }
        Ok(())
    }

    fn validate_flag_constraints(
        &self,
        path: &[String],
        inherited: &[&Flag],
    ) -> Result<(), BuildError> {
        let mut known: HashMap<String, &str> = HashMap::new();
        for flag in self
            .flags
            .iter()
            .chain(self.persistent_flags.iter())
            .chain(inherited.iter().copied())
        {
            for name in flag_long_names(flag) {
                known.insert(name.to_owned(), flag.name.as_str());
                if self.normalize_flag_names {
                    known.insert(normalized_flag_name(name), flag.name.as_str());
                }
            }
        }

        let groups = self
            .required_together
            .iter()
            .chain(self.one_required.iter())
            .chain(self.mutually_exclusive.iter());
        for group in groups {
            if group.is_empty() {
                return Err(BuildError::new(
                    path,
                    "flag constraint group cannot be empty",
                ));
            }
            let mut seen = HashSet::new();
            for name in group {
                let lookup = if self.normalize_flag_names {
                    normalized_flag_name(name)
                } else {
                    name.clone()
                };
                let Some(canonical) = known.get(lookup.as_str()).copied() else {
                    return Err(BuildError::new(
                        path,
                        format!("flag constraint references unknown flag '--{name}'"),
                    ));
                };
                if !seen.insert(canonical) {
                    return Err(BuildError::new(
                        path,
                        format!("flag constraint group repeats '--{name}'"),
                    ));
                }
            }
        }

        Ok(())
    }

    fn validate_positionals(&self, path: &[String]) -> Result<(), BuildError> {
        let mut last_optional: Option<&str> = None;
        let mut seen: HashSet<&str> = HashSet::new();
        for (index, positional) in self.positionals.iter().enumerate() {
            if positional.name.is_empty() {
                return Err(BuildError::new(path, "positional name cannot be empty"));
            }
            if !seen.insert(positional.name.as_str()) {
                return Err(BuildError::new(
                    path,
                    format!("duplicate positional argument '{}'", positional.name),
                ));
            }
            if positional.min > 0 {
                if let Some(optional) = last_optional {
                    return Err(BuildError::new(
                        path,
                        format!(
                            "optional positional argument '{optional}' cannot appear before required positional argument '{}'",
                            positional.name
                        ),
                    ));
                }
            } else {
                last_optional = Some(&positional.name);
            }

            let takes_multiple = positional.max != Some(1);
            if takes_multiple && index + 1 != self.positionals.len() {
                return Err(BuildError::new(
                    path,
                    format!(
                        "variadic positional argument '{}' must be the last positional argument",
                        positional.name
                    ),
                ));
            }
        }

        Ok(())
    }

    fn validate_handlers(&self, path: &[String]) -> Result<(), BuildError> {
        if self.duplicate_handler {
            return Err(BuildError::new(
                path,
                "command defines a duplicate action or hook",
            ));
        }
        if self.subcommands.is_empty() && !self.is_runnable() {
            return Err(BuildError::new(
                path,
                format!(
                    "command '{}' is not runnable and has no subcommands",
                    self.name
                ),
            ));
        }
        Ok(())
    }
}
