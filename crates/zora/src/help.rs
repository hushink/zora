use std::io::{self, Write};

#[cfg(feature = "color")]
use crate::ColorChoice;
use crate::command::subcommand_matches;
use crate::{Command, Flag, Group, ValueParser};

/// A section of a command's help output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpSection {
    /// The usage line.
    Usage,
    /// Positional arguments with descriptions.
    Arguments,
    /// Command aliases.
    Aliases,
    /// Example invocations.
    Examples,
    /// Available subcommands.
    Commands,
    /// Local and persistent flags.
    Flags,
    /// Inherited persistent flags.
    GlobalFlags,
}

/// Renders help output for a command.
pub trait HelpRenderer {
    /// Renders help for `command` using the given usage prefix.
    fn render(
        &self,
        command: &Command,
        usage_prefix: &str,
        inherited: &[&Flag],
        writer: &mut dyn Write,
    ) -> io::Result<()>;
}

/// The default help renderer.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultHelpRenderer;

impl HelpRenderer for DefaultHelpRenderer {
    fn render(
        &self,
        command: &Command,
        usage_prefix: &str,
        inherited: &[&Flag],
        writer: &mut dyn Write,
    ) -> io::Result<()> {
        command.render_help_inner(usage_prefix, inherited, writer)
    }
}

/// Renders the usage line shown after a usage or build error.
pub trait UsageRenderer {
    /// Renders usage for `command` at the optional command path.
    fn render_usage(
        &self,
        command: &Command,
        path: Option<&[String]>,
        writer: &mut dyn Write,
    ) -> io::Result<()>;
}

/// The default usage renderer.
#[derive(Debug, Clone, Copy, Default)]
pub struct DefaultUsageRenderer;

impl UsageRenderer for DefaultUsageRenderer {
    fn render_usage(
        &self,
        command: &Command,
        path: Option<&[String]>,
        writer: &mut dyn Write,
    ) -> io::Result<()> {
        let usage = path
            .and_then(|path| command.usage_for_path_line(path))
            .unwrap_or_else(|| command.usage_line());
        writeln!(writer, "{usage}")
    }
}

impl Command {
    /// Renders help with a custom renderer to `writer`.
    pub fn render_help_with(
        &self,
        renderer: &dyn HelpRenderer,
        writer: &mut dyn Write,
    ) -> io::Result<()> {
        let prefix = self.bin_name.clone().unwrap_or_else(|| self.name.clone());
        renderer.render(self, &prefix, &[], writer)
    }

    /// Renders help for the command at `path` with a custom renderer.
    pub fn render_help_for_path_with(
        &self,
        path: &[String],
        renderer: &dyn HelpRenderer,
        writer: &mut dyn Write,
    ) -> io::Result<()> {
        let Some(commands) = self.command_path(path) else {
            return Ok(());
        };
        let Some(target) = commands.last() else {
            return Ok(());
        };

        let mut inherited: Vec<&Flag> = Vec::new();
        for command in &commands[..commands.len() - 1] {
            inherited.extend(command.persistent_flags.iter());
        }

        let mut segments = path.to_vec();
        if let Some(bin_name) = &self.bin_name
            && let Some(first) = segments.first_mut()
        {
            *first = bin_name.clone();
        }
        let prefix = segments.join(" ");
        renderer.render(target, &prefix, &inherited, writer)
    }

    /// Renders the usage block to `writer`.
    pub fn render_usage_to(&self, writer: &mut dyn Write) -> io::Result<()> {
        let builtin_help = self.builtin_help_flag(&[]);
        let builtin_version = self.builtin_version_flag(&[]);
        let has_flags = !self.flags.is_empty()
            || !self.persistent_flags.is_empty()
            || builtin_help.is_some()
            || builtin_version.is_some();
        let parts = self.usage_parts(has_flags);
        let name = self.bin_name.as_deref().unwrap_or(&self.name);
        let color = self.use_color();

        writeln!(writer, "{}", styled_heading("Usage:", color))?;
        if parts.is_empty() {
            writeln!(writer, "  {name}")
        } else {
            writeln!(writer, "  {name} {}", parts.join(" "))
        }
    }

    /// Returns the single-line usage string without a `Usage:` prefix.
    pub fn usage(&self) -> String {
        let builtin_help = self.builtin_help_flag(&[]);
        let builtin_version = self.builtin_version_flag(&[]);
        let has_flags = !self.flags.is_empty()
            || !self.persistent_flags.is_empty()
            || builtin_help.is_some()
            || builtin_version.is_some();
        let parts = self.usage_parts(has_flags);
        let name = self.bin_name.as_deref().unwrap_or(&self.name);
        if parts.is_empty() {
            name.to_owned()
        } else {
            format!("{name} {}", parts.join(" "))
        }
    }

    fn use_color(&self) -> bool {
        #[cfg(feature = "color")]
        {
            match self.color {
                ColorChoice::Never => false,
                ColorChoice::Always => true,
                ColorChoice::Auto => {
                    if std::env::var_os("NO_COLOR").is_some() {
                        false
                    } else if std::env::var_os("CLICOLOR_FORCE").is_some_and(|value| value != "0") {
                        true
                    } else {
                        use std::io::IsTerminal;
                        std::io::stdout().is_terminal()
                    }
                }
            }
        }
        #[cfg(not(feature = "color"))]
        {
            false
        }
    }

    fn resolved_width(&self) -> usize {
        self.term_width
            .or_else(|| {
                std::env::var("COLUMNS")
                    .ok()
                    .and_then(|value| value.parse().ok())
            })
            .unwrap_or(80)
    }

    /// Renders help for this command to `writer`.
    pub fn render_help_to(&self, writer: &mut dyn Write) -> io::Result<()> {
        let prefix = self.bin_name.clone().unwrap_or_else(|| self.name.clone());
        match &self.help_renderer {
            Some(renderer) => renderer.render(self, &prefix, &[], writer),
            None => DefaultHelpRenderer.render(self, &prefix, &[], writer),
        }
    }

    /// Renders help for the command at `path` to `writer`.
    pub fn render_help_for_path(&self, path: &[String], writer: &mut dyn Write) -> io::Result<()> {
        let Some(commands) = self.command_path(path) else {
            return Ok(());
        };
        let Some(target) = commands.last() else {
            return Ok(());
        };

        let mut inherited: Vec<&Flag> = Vec::new();
        for command in &commands[..commands.len() - 1] {
            inherited.extend(command.persistent_flags.iter());
        }

        let mut segments = path.to_vec();
        if let Some(bin_name) = &self.bin_name
            && let Some(first) = segments.first_mut()
        {
            *first = bin_name.clone();
        }
        let prefix = segments.join(" ");
        let renderer = commands
            .iter()
            .rev()
            .find_map(|command| command.help_renderer.as_deref());
        match renderer {
            Some(renderer) => renderer.render(target, &prefix, &inherited, writer),
            None => DefaultHelpRenderer.render(target, &prefix, &inherited, writer),
        }
    }

    pub(crate) fn render_error_usage_to(
        &self,
        path: Option<&[String]>,
        writer: &mut (dyn Write + Send),
    ) -> io::Result<()> {
        let renderer = path
            .and_then(|path| self.command_path(path))
            .and_then(|commands| {
                commands
                    .iter()
                    .rev()
                    .find_map(|command| command.usage_renderer.as_deref())
            })
            .or(self.usage_renderer.as_deref());
        match renderer {
            Some(renderer) => renderer.render_usage(self, path, writer),
            None => DefaultUsageRenderer.render_usage(self, path, writer),
        }
    }

    fn render_help_inner(
        &self,
        usage_prefix: &str,
        inherited: &[&Flag],
        writer: &mut dyn Write,
    ) -> io::Result<()> {
        if let Some(about) = self.long_about.as_ref().or(self.about.as_ref()) {
            writeln!(writer, "{about}")?;
            writeln!(writer)?;
        }
        if let Some(before) = &self.before_help {
            writeln!(writer, "{before}")?;
            writeln!(writer)?;
        }

        let color = self.use_color();
        let term_width = self.resolved_width();
        let builtin_help = self.builtin_help_flag(inherited);
        let builtin_version = self.builtin_version_flag(inherited);
        let mut visible_flags: Vec<&Flag> = self
            .flags
            .iter()
            .chain(self.persistent_flags.iter())
            .filter(|flag| flag.deprecated.is_none() && !flag.hidden)
            .collect();
        if let Some(flag) = &builtin_help {
            visible_flags.push(flag);
        }
        if let Some(flag) = &builtin_version {
            visible_flags.push(flag);
        }
        let visible_inherited: Vec<&Flag> = inherited
            .iter()
            .copied()
            .filter(|flag| flag.deprecated.is_none() && !flag.hidden)
            .collect();
        let builtin_commands = self.builtin_command_rows();

        let mut first = true;
        for section in &self.help_sections {
            let mut buffer = Vec::new();
            let wrote = match section {
                HelpSection::Usage => {
                    let has_flags = !visible_flags.is_empty() || !visible_inherited.is_empty();
                    let usage_parts = self.usage_parts(has_flags);
                    writeln!(&mut buffer, "{}", styled_heading("Usage:", color))?;
                    if usage_parts.is_empty() {
                        writeln!(&mut buffer, "  {usage_prefix}")?;
                    } else {
                        writeln!(&mut buffer, "  {usage_prefix} {}", usage_parts.join(" "))?;
                    }
                    true
                }
                HelpSection::Arguments => {
                    self.write_arguments_section(color, term_width, &mut buffer)?
                }
                HelpSection::Aliases => self.write_aliases_section(color, &mut buffer)?,
                HelpSection::Examples => self.write_examples_section(color, &mut buffer)?,
                HelpSection::Commands => {
                    self.write_commands_section(color, term_width, &builtin_commands, &mut buffer)?
                }
                HelpSection::Flags => {
                    self.write_flags_section(color, term_width, &visible_flags, &mut buffer)?
                }
                HelpSection::GlobalFlags => self.write_global_flags_section(
                    color,
                    term_width,
                    &visible_inherited,
                    &mut buffer,
                )?,
            };

            if !wrote {
                continue;
            }
            if !first {
                writeln!(writer)?;
            }
            writer.write_all(&buffer)?;
            first = false;
        }

        if let Some(after) = &self.after_help {
            if !first {
                writeln!(writer)?;
            }
            writeln!(writer, "{after}")?;
        }

        if !self.subcommands.is_empty() {
            writeln!(writer)?;
            writeln!(
                writer,
                "Use \"{usage_prefix} [command] --help\" for more information about a command."
            )?;
        }

        Ok(())
    }

    fn write_arguments_section(
        &self,
        color: bool,
        term_width: usize,
        writer: &mut dyn Write,
    ) -> io::Result<bool> {
        let rows: Vec<(String, String)> = self
            .positionals
            .iter()
            .filter_map(|positional| {
                let help = positional.help_text()?;
                let label = if positional.is_required() {
                    format!("<{}>", positional.name())
                } else {
                    format!("[{}]", positional.name())
                };
                Some((label, help.to_owned()))
            })
            .collect();
        if rows.is_empty() {
            return Ok(false);
        }
        writeln!(writer, "{}", styled_heading("Arguments:", color))?;
        write_rows(writer, &rows, term_width)?;
        Ok(true)
    }

    fn write_aliases_section(&self, color: bool, writer: &mut dyn Write) -> io::Result<bool> {
        if self.aliases.is_empty() {
            return Ok(false);
        }
        writeln!(writer, "{}", styled_heading("Aliases:", color))?;
        writeln!(writer, "  {}, {}", self.name, self.aliases.join(", "))?;
        Ok(true)
    }

    fn write_examples_section(&self, color: bool, writer: &mut dyn Write) -> io::Result<bool> {
        let Some(examples) = &self.examples else {
            return Ok(false);
        };
        writeln!(writer, "{}", styled_heading("Examples:", color))?;
        for line in examples.lines() {
            writeln!(writer, "  {line}")?;
        }
        Ok(true)
    }

    fn write_commands_section(
        &self,
        color: bool,
        term_width: usize,
        builtins: &[(String, String)],
        writer: &mut dyn Write,
    ) -> io::Result<bool> {
        if self.subcommands.is_empty() {
            return Ok(false);
        }

        let mut wrote = false;
        if self.groups.is_empty() {
            writeln!(writer, "{}", styled_heading("Available Commands:", color))?;
            let mut rows = self.visible_command_rows(None);
            rows.extend_from_slice(builtins);
            if self.sort_commands {
                rows.sort_by(|left, right| left.0.cmp(&right.0));
            }
            write_rows(writer, &rows, term_width)?;
            wrote = true;
        } else {
            let mut groups: Vec<&Group> = self.groups.iter().collect();
            groups.sort_by_key(|group| group.order);
            let known: Vec<&str> = self.groups.iter().map(|group| group.id.as_str()).collect();

            for group in groups {
                let mut rows = self.visible_command_rows(Some(group.id.as_str()));
                if rows.is_empty() {
                    continue;
                }
                if self.sort_commands {
                    rows.sort_by(|left, right| left.0.cmp(&right.0));
                }
                if wrote {
                    writeln!(writer)?;
                }
                writeln!(
                    writer,
                    "{}",
                    styled_heading(&format!("{}:", group.heading), color)
                )?;
                write_rows(writer, &rows, term_width)?;
                wrote = true;
            }

            let mut ungrouped = self.ungrouped_command_rows(&known);
            ungrouped.extend_from_slice(builtins);
            if !ungrouped.is_empty() {
                if self.sort_commands {
                    ungrouped.sort_by(|left, right| left.0.cmp(&right.0));
                }
                if wrote {
                    writeln!(writer)?;
                }
                writeln!(writer, "{}", styled_heading("Additional Commands:", color))?;
                write_rows(writer, &ungrouped, term_width)?;
                wrote = true;
            }
        }

        Ok(wrote)
    }

    fn write_flags_section(
        &self,
        color: bool,
        term_width: usize,
        flags: &[&Flag],
        writer: &mut dyn Write,
    ) -> io::Result<bool> {
        if flags.is_empty() {
            return Ok(false);
        }
        writeln!(writer, "{}", styled_heading("Flags:", color))?;
        self.write_flag_rows_grouped(color, term_width, flags, writer)?;
        Ok(true)
    }

    fn write_flag_rows_grouped(
        &self,
        color: bool,
        term_width: usize,
        flags: &[&Flag],
        writer: &mut dyn Write,
    ) -> io::Result<()> {
        if self.flag_groups.is_empty() {
            return write_flag_rows(writer, flags, self.sort_flags, term_width);
        }

        let known: Vec<&str> = self
            .flag_groups
            .iter()
            .map(|group| group.id.as_str())
            .collect();
        let ungrouped: Vec<&Flag> = flags
            .iter()
            .copied()
            .filter(|flag| {
                flag.help_group
                    .as_deref()
                    .is_none_or(|id| !known.contains(&id))
            })
            .collect();
        let mut wrote = false;
        if !ungrouped.is_empty() {
            write_flag_rows(writer, &ungrouped, self.sort_flags, term_width)?;
            wrote = true;
        }

        let mut groups: Vec<&Group> = self.flag_groups.iter().collect();
        groups.sort_by_key(|group| group.order);
        for group in groups {
            let grouped: Vec<&Flag> = flags
                .iter()
                .copied()
                .filter(|flag| flag.help_group.as_deref() == Some(group.id.as_str()))
                .collect();
            if grouped.is_empty() {
                continue;
            }
            if wrote {
                writeln!(writer)?;
            }
            writeln!(
                writer,
                "  {}",
                styled_heading(&format!("{}:", group.heading), color)
            )?;
            write_flag_rows(writer, &grouped, self.sort_flags, term_width)?;
            wrote = true;
        }
        Ok(())
    }

    fn write_global_flags_section(
        &self,
        color: bool,
        term_width: usize,
        flags: &[&Flag],
        writer: &mut dyn Write,
    ) -> io::Result<bool> {
        if flags.is_empty() {
            return Ok(false);
        }
        writeln!(writer, "{}", styled_heading("Global Flags:", color))?;
        write_flag_rows(writer, flags, self.sort_flags, term_width)?;
        Ok(true)
    }

    fn visible_command_rows(&self, group: Option<&str>) -> Vec<(String, String)> {
        self.subcommands
            .iter()
            .filter(|command| !command.hidden && command.deprecated.is_none())
            .filter(|command| group.is_none_or(|id| command.group_id.as_deref() == Some(id)))
            .map(|command| {
                (
                    command.name.clone(),
                    command.about.clone().unwrap_or_default(),
                )
            })
            .collect()
    }

    fn ungrouped_command_rows(&self, known: &[&str]) -> Vec<(String, String)> {
        self.subcommands
            .iter()
            .filter(|command| !command.hidden && command.deprecated.is_none())
            .filter(|command| {
                command
                    .group_id
                    .as_deref()
                    .is_none_or(|id| !known.contains(&id))
            })
            .map(|command| {
                (
                    command.name.clone(),
                    command.about.clone().unwrap_or_default(),
                )
            })
            .collect()
    }

    fn builtin_command_rows(&self) -> Vec<(String, String)> {
        let mut rows = Vec::new();
        if self.help_command_enabled
            && !self
                .subcommands
                .iter()
                .any(|command| subcommand_matches(self, command, "help"))
        {
            rows.push(("help".to_owned(), "Print this help message".to_owned()));
        }
        if self.completion_command_enabled
            && !self.completion_command_hidden
            && !self
                .subcommands
                .iter()
                .any(|command| subcommand_matches(self, command, "completion"))
        {
            rows.push((
                "completion".to_owned(),
                "Generate shell completion scripts".to_owned(),
            ));
        }
        rows
    }

    /// Renders the version line to `writer`.
    pub fn render_version_to(&self, writer: &mut dyn Write) -> io::Result<()> {
        if let Some(version) = &self.version {
            let name = self.bin_name.as_deref().unwrap_or(&self.name);
            writeln!(
                writer,
                "{}",
                version_line(self.version_template.as_deref(), name, version)
            )?;
        }
        Ok(())
    }

    /// Renders the version line for the command at `path` to `writer`.
    pub fn render_version_for_path(
        &self,
        path: &[String],
        writer: &mut dyn Write,
    ) -> io::Result<()> {
        let Some(commands) = self.command_path(path) else {
            return Ok(());
        };
        let Some(target) = commands.last() else {
            return Ok(());
        };
        let Some(version) = target.version_text() else {
            return Ok(());
        };

        let mut segments = path.to_vec();
        if let Some(bin_name) = &self.bin_name
            && let Some(first) = segments.first_mut()
        {
            *first = bin_name.clone();
        }
        let template = commands
            .iter()
            .rev()
            .find_map(|command| command.version_template.as_deref());
        writeln!(
            writer,
            "{}",
            version_line(template, &segments.join(" "), version)
        )
    }

    /// Returns the usage line for the command at `path`, including its
    /// ancestors and inherited persistent flags.
    pub fn usage_for_path(&self, path: &[String]) -> Option<String> {
        let commands = self.command_path(path)?;
        let target = commands.last()?;

        let mut inherited: Vec<&Flag> = Vec::new();
        for command in &commands[..commands.len() - 1] {
            inherited.extend(command.persistent_flags.iter());
        }

        let builtin_help = target.builtin_help_flag(&inherited);
        let builtin_version = target.builtin_version_flag(&inherited);
        let has_flags = !target.flags.is_empty()
            || !target.persistent_flags.is_empty()
            || !inherited.is_empty()
            || builtin_help.is_some()
            || builtin_version.is_some();
        let parts = target.usage_parts(has_flags);

        let mut segments = path.to_vec();
        if let Some(bin_name) = &self.bin_name
            && let Some(first) = segments.first_mut()
        {
            *first = bin_name.clone();
        }
        let prefix = segments.join(" ");

        let mut line = prefix;
        if !parts.is_empty() {
            line.push(' ');
            line.push_str(&parts.join(" "));
        }
        Some(line)
    }

    pub(crate) fn usage_for_path_line(&self, path: &[String]) -> Option<String> {
        self.usage_for_path(path)
            .map(|line| format!("Usage: {line}"))
    }

    pub(crate) fn usage_line(&self) -> String {
        let builtin_help = self.builtin_help_flag(&[]);
        let builtin_version = self.builtin_version_flag(&[]);
        let has_flags = !self.flags.is_empty()
            || !self.persistent_flags.is_empty()
            || builtin_help.is_some()
            || builtin_version.is_some();
        let parts = self.usage_parts(has_flags);
        let name = self.bin_name.as_deref().unwrap_or(&self.name);
        let mut line = format!("Usage: {name}");
        if !parts.is_empty() {
            line.push(' ');
            line.push_str(&parts.join(" "));
        }
        line
    }

    fn usage_parts(&self, has_flags: bool) -> Vec<String> {
        let mut parts = Vec::new();
        if has_flags {
            parts.push("[flags]".to_owned());
        }
        for positional in &self.positionals {
            parts.push(match (positional.max.is_none(), positional.min) {
                (true, 0) => format!("[{}]...", positional.name),
                (true, _) => format!("<{}>...", positional.name),
                (false, 0) => format!("[{}]", positional.name),
                (false, _) => format!("<{}>", positional.name),
            });
        }
        if !self.subcommands.is_empty() {
            parts.push("<command>".to_owned());
        }
        parts
    }

    fn builtin_help_flag(&self, inherited: &[&Flag]) -> Option<Flag> {
        if !self.help_flag_enabled {
            return None;
        }

        let all_flags = || {
            self.flags
                .iter()
                .chain(self.persistent_flags.iter())
                .chain(inherited.iter().copied())
        };
        if all_flags().any(|flag| flag.name == "help") {
            return None;
        }

        let mut flag = Flag::new("help", ValueParser::bool()).help("Print help");
        if !all_flags().any(|flag| flag.short == Some('h')) {
            flag = flag.short('h');
        }
        Some(flag)
    }

    fn builtin_version_flag(&self, inherited: &[&Flag]) -> Option<Flag> {
        if self.version.is_none() || !self.version_flag_enabled {
            return None;
        }

        let all_flags = || {
            self.flags
                .iter()
                .chain(self.persistent_flags.iter())
                .chain(inherited.iter().copied())
        };
        if all_flags().any(|flag| flag.name == "version") {
            return None;
        }

        let mut flag = Flag::new("version", ValueParser::bool()).help("Print version");
        if !all_flags().any(|flag| flag.short == Some('V')) {
            flag = flag.short('V');
        }
        Some(flag)
    }
}

fn version_line(template: Option<&str>, name: &str, version: &str) -> String {
    match template {
        Some(template) => template
            .replace("{name}", name)
            .replace("{version}", version),
        None => format!("{name} {version}"),
    }
}

fn write_flag_rows(
    writer: &mut dyn Write,
    flags: &[&Flag],
    sort: bool,
    term_width: usize,
) -> io::Result<()> {
    let mut rows: Vec<(String, String)> = flags
        .iter()
        .map(|flag| {
            let mut left = match flag.short {
                Some(short) => format!("-{short}, --{}", flag.name),
                None => format!("    --{}", flag.name),
            };
            if flag.parser.takes_value {
                let value_name = flag.value_name.as_deref().unwrap_or(flag.name.as_str());
                if flag.require_equals {
                    if flag.default_missing_value.is_some() {
                        left.push_str(&format!("[=<{value_name}>]"));
                    } else {
                        left.push_str(&format!("=<{value_name}>"));
                    }
                } else if flag.default_missing_value.is_some() {
                    left.push_str(&format!("[=<{value_name}>]"));
                } else {
                    left.push_str(&format!(" <{value_name}>"));
                }
            }
            let mut description = flag.help.clone().unwrap_or_default();
            if flag.required {
                if !description.is_empty() {
                    description.push(' ');
                }
                description.push_str("(required)");
            }
            if !flag.hide_default_value
                && let Some(default) = &flag.default_value
            {
                if !description.is_empty() {
                    description.push(' ');
                }
                description.push_str(&format!("[default: {}]", default.to_string_lossy()));
            }
            if !flag.hide_env
                && let Some(env) = &flag.env
            {
                if !description.is_empty() {
                    description.push(' ');
                }
                description.push_str(&format!("[env: {env}]"));
            }
            if !flag.hide_aliases && !flag.aliases.is_empty() {
                if !description.is_empty() {
                    description.push(' ');
                }
                description.push_str(&format!("[aliases: {}]", flag.aliases.join(", ")));
            }
            if !flag.hide_possible_values && !flag.possible_values.is_empty() {
                if !description.is_empty() {
                    description.push(' ');
                }
                description.push_str(&format!(
                    "[possible values: {}]",
                    flag.possible_values.join(", ")
                ));
            }
            (left, description)
        })
        .collect();
    if sort {
        rows.sort_by(|left, right| left.0.cmp(&right.0));
    }
    write_rows(writer, &rows, term_width)
}

fn write_rows(
    writer: &mut dyn Write,
    rows: &[(String, String)],
    term_width: usize,
) -> io::Result<()> {
    let width = rows
        .iter()
        .map(|(left, _)| display_width(left))
        .max()
        .unwrap_or(0);

    for (left, right) in rows {
        if right.is_empty() {
            writeln!(writer, "  {left}")?;
            continue;
        }

        let pad = width.saturating_sub(display_width(left));
        let prefix_width = 2 + width + 2;
        let available = term_width.saturating_sub(prefix_width).max(1);
        for (index, line) in wrap_words(right, available).iter().enumerate() {
            if index == 0 {
                writeln!(writer, "  {left}{}{line}", " ".repeat(pad + 2))?;
            } else {
                writeln!(writer, "{}{line}", " ".repeat(prefix_width))?;
            }
        }
    }

    Ok(())
}

fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        let word_width = display_width(word);
        if current.is_empty() {
            if word_width <= width {
                current.push_str(word);
            } else {
                let mut chunks = split_long_word(word, width);
                current = chunks.pop().unwrap_or_default();
                lines.extend(chunks);
            }
        } else if display_width(&current) + 1 + word_width <= width {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            if word_width <= width {
                current.push_str(word);
            } else {
                let mut chunks = split_long_word(word, width);
                current = chunks.pop().unwrap_or_default();
                lines.extend(chunks);
            }
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn split_long_word(word: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut chunks = Vec::new();
    let mut chunk = String::new();
    let mut chunk_width = 0usize;

    for character in word.chars() {
        let character_width = char_display_width(character);
        if !chunk.is_empty() && chunk_width + character_width > width {
            chunks.push(std::mem::take(&mut chunk));
            chunk_width = 0;
        }
        chunk.push(character);
        chunk_width += character_width;
        if chunk_width >= width {
            chunks.push(std::mem::take(&mut chunk));
            chunk_width = 0;
        }
    }

    if !chunk.is_empty() {
        chunks.push(chunk);
    }
    chunks
}

#[cfg(feature = "color")]
fn display_width(text: &str) -> usize {
    unicode_width::UnicodeWidthStr::width(text)
}

#[cfg(not(feature = "color"))]
fn display_width(text: &str) -> usize {
    text.chars().count()
}

#[cfg(feature = "color")]
fn char_display_width(character: char) -> usize {
    unicode_width::UnicodeWidthChar::width(character).unwrap_or(0)
}

#[cfg(not(feature = "color"))]
fn char_display_width(_character: char) -> usize {
    1
}

#[cfg(feature = "color")]
fn styled_heading(text: &str, enabled: bool) -> String {
    if enabled {
        let style = anstyle::Style::new().bold();
        format!("{}{text}{}", style.render(), style.render_reset())
    } else {
        text.to_owned()
    }
}

#[cfg(not(feature = "color"))]
fn styled_heading(text: &str, _enabled: bool) -> String {
    text.to_owned()
}
