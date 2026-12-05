//! Documentation generation for zora command-line applications.

#![deny(missing_docs)]
#![deny(unsafe_code)]

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use zora::{Command, Flag, Positional};

/// Options for man page generation.
#[derive(Debug, Clone)]
pub struct ManOptions {
    section: String,
    date: Option<String>,
    source: Option<String>,
    manual: Option<String>,
}

impl Default for ManOptions {
    fn default() -> Self {
        Self {
            section: "1".to_owned(),
            date: None,
            source: None,
            manual: None,
        }
    }
}

impl ManOptions {
    /// Creates options with the default man section (`1`).
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the man section.
    pub fn section(mut self, section: impl Into<String>) -> Self {
        self.section = section.into();
        self
    }

    /// Sets the date shown in the man page header.
    pub fn date(mut self, date: impl Into<String>) -> Self {
        self.date = Some(date.into());
        self
    }

    /// Sets the source shown in the man page header.
    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Sets the manual name shown in the man page header.
    pub fn manual(mut self, manual: impl Into<String>) -> Self {
        self.manual = Some(manual.into());
        self
    }

    fn section_value(&self) -> &str {
        if self.section.is_empty() {
            "1"
        } else {
            &self.section
        }
    }

    fn section_suffix(&self) -> String {
        let suffix: String = self
            .section_value()
            .chars()
            .filter(|character| character.is_ascii_alphanumeric())
            .collect();
        if suffix.is_empty() {
            "1".to_owned()
        } else {
            suffix
        }
    }
}

fn th_quote(value: &str) -> String {
    let escaped = value.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\"")
}

/// Renders Markdown documentation for a command.
pub fn render_markdown(command: &Command) -> String {
    render_markdown_with_inherited(command, &[])
}

/// Renders Markdown documentation for a command, listing persistent flags
/// inherited from ancestor commands under a `Global Flags` section.
pub fn render_markdown_with_inherited(command: &Command, inherited: &[&Flag]) -> String {
    render_markdown_with_links(command, inherited, "", &command.usage())
}

fn render_markdown_with_links(
    command: &Command,
    inherited: &[&Flag],
    link_base: &str,
    usage: &str,
) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# {}", command.name());
    let _ = writeln!(out);

    if let Some(about) = command.long_about_text().or(command.about_text()) {
        let _ = writeln!(out, "{about}");
        let _ = writeln!(out);
    }
    if let Some(version) = command.version_text() {
        let _ = writeln!(out, "**Version:** {version}");
        let _ = writeln!(out);
    }
    if !command.aliases().is_empty() {
        let _ = writeln!(out, "**Aliases:** {}", command.aliases().join(", "));
        let _ = writeln!(out);
    }

    let _ = writeln!(out, "## Usage");
    let _ = writeln!(out);
    let _ = writeln!(out, "```text");
    let _ = writeln!(out, "{usage}");
    let _ = writeln!(out, "```");
    let _ = writeln!(out);

    if let Some(examples) = command.examples() {
        let _ = writeln!(out, "## Examples");
        let _ = writeln!(out);
        let _ = writeln!(out, "```text");
        let _ = writeln!(out, "{examples}");
        let _ = writeln!(out, "```");
        let _ = writeln!(out);
    }

    let subcommands: Vec<&Command> = visible_subcommands(command).collect();
    if !subcommands.is_empty() {
        let _ = writeln!(out, "## Commands");
        let _ = writeln!(out);
        for subcommand in subcommands {
            let about = subcommand.about_text().unwrap_or("");
            let deprecated = if subcommand.is_deprecated() {
                " (deprecated)"
            } else {
                ""
            };
            if about.is_empty() {
                let _ = writeln!(
                    out,
                    "- [`{}`]({link_base}{}.md){deprecated}",
                    subcommand.name(),
                    subcommand.name()
                );
            } else {
                let _ = writeln!(
                    out,
                    "- [`{}`]({link_base}{}.md) — {about}{deprecated}",
                    subcommand.name(),
                    subcommand.name()
                );
            }
        }
        let _ = writeln!(out);
    }

    if !command.positionals().is_empty() {
        let _ = writeln!(out, "## Arguments");
        let _ = writeln!(out);
        let _ = writeln!(out, "| Name | Required | Description |");
        let _ = writeln!(out, "| --- | --- | --- |");
        for positional in command.positionals() {
            let required = if positional.is_required() {
                "yes"
            } else {
                "no"
            };
            let _ = writeln!(
                out,
                "| `{}` | {required} | {} |",
                markdown_escape(positional.name()),
                markdown_escape(&positional_detail(positional))
            );
        }
        let _ = writeln!(out);
    }

    let flags: Vec<&Flag> = command
        .flags()
        .filter(|flag| !flag.is_deprecated() && !flag.is_hidden())
        .collect();
    if !flags.is_empty() {
        let _ = writeln!(out, "## Flags");
        let _ = writeln!(out);
        let _ = writeln!(out, "| Flag | Description |");
        let _ = writeln!(out, "| --- | --- |");
        for flag in flags {
            let _ = writeln!(
                out,
                "| `{}` | {} |",
                markdown_escape(&flag_label(flag)),
                markdown_escape(&flag_description(flag))
            );
        }
        let _ = writeln!(out);
    }

    let inherited: Vec<&Flag> = inherited
        .iter()
        .copied()
        .filter(|flag| !flag.is_deprecated() && !flag.is_hidden())
        .collect();
    if !inherited.is_empty() {
        let _ = writeln!(out, "## Global Flags");
        let _ = writeln!(out);
        let _ = writeln!(out, "| Flag | Description |");
        let _ = writeln!(out, "| --- | --- |");
        for flag in inherited {
            let _ = writeln!(
                out,
                "| `{}` | {} |",
                markdown_escape(&flag_label(flag)),
                markdown_escape(&flag_description(flag))
            );
        }
        let _ = writeln!(out);
    }

    out
}

/// Renders a man page for a command.
pub fn render_man(command: &Command) -> String {
    render_man_with_inherited(command, &[])
}

/// Renders a man page for a command with custom header options.
pub fn render_man_with_options(command: &Command, options: &ManOptions) -> String {
    render_man_with_inherited_and_options(command, &[], options)
}

/// Renders a man page for a command, listing persistent flags inherited from
/// ancestor commands under a `GLOBAL OPTIONS` section.
pub fn render_man_with_inherited(command: &Command, inherited: &[&Flag]) -> String {
    render_man_with_inherited_and_options(command, inherited, &ManOptions::default())
}

/// Renders a man page with inherited flags and custom header options.
pub fn render_man_with_inherited_and_options(
    command: &Command,
    inherited: &[&Flag],
    options: &ManOptions,
) -> String {
    render_man_inner(command, inherited, &command.usage(), options)
}

fn render_man_inner(
    command: &Command,
    inherited: &[&Flag],
    usage: &str,
    options: &ManOptions,
) -> String {
    let mut out = String::new();
    let mut header = format!(
        ".TH {} {}",
        command.name().to_uppercase(),
        options.section_value()
    );
    if options.date.is_some() || options.source.is_some() || options.manual.is_some() {
        for value in [&options.date, &options.source, &options.manual] {
            header.push(' ');
            match value {
                Some(value) => header.push_str(&th_quote(value)),
                None => header.push_str("\"\""),
            }
        }
    }
    let _ = writeln!(out, "{header}");
    let _ = writeln!(out, ".SH NAME");
    let _ = writeln!(
        out,
        "{} \\- {}",
        roff_escape(command.name()),
        roff_escape(command.about_text().unwrap_or(""))
    );

    let _ = writeln!(out, ".SH SYNOPSIS");
    let (program, rest) = usage.split_once(' ').unwrap_or((usage, ""));
    let _ = writeln!(out, ".B {}", roff_escape(program));
    if !rest.is_empty() {
        let _ = writeln!(out, "{}", roff_escape(rest));
    }

    if let Some(about) = command.long_about_text().or(command.about_text()) {
        let _ = writeln!(out, ".SH DESCRIPTION");
        let _ = writeln!(out, "{}", roff_escape(about));
    }
    if let Some(version) = command.version_text() {
        let _ = writeln!(out, ".SH VERSION");
        let _ = writeln!(out, "{version}");
    }
    if !command.aliases().is_empty() {
        let _ = writeln!(out, ".SH ALIASES");
        let _ = writeln!(out, "{}", roff_escape(&command.aliases().join(", ")));
    }
    if let Some(examples) = command.examples() {
        let _ = writeln!(out, ".SH EXAMPLES");
        let _ = writeln!(out, ".nf");
        let _ = writeln!(out, "{}", roff_escape(examples));
        let _ = writeln!(out, ".fi");
    }

    let subcommands: Vec<&Command> = visible_subcommands(command).collect();
    if !subcommands.is_empty() {
        let _ = writeln!(out, ".SH COMMANDS");
        for subcommand in subcommands {
            let _ = writeln!(out, ".TP");
            let _ = writeln!(out, ".B {}", roff_escape(subcommand.name()));
            let deprecated = if subcommand.is_deprecated() {
                " (deprecated)"
            } else {
                ""
            };
            let _ = writeln!(
                out,
                "{}{deprecated}",
                roff_escape(subcommand.about_text().unwrap_or(""))
            );
        }
    }

    if !command.positionals().is_empty() {
        let _ = writeln!(out, ".SH ARGUMENTS");
        for positional in command.positionals() {
            let _ = writeln!(out, ".TP");
            let _ = writeln!(out, ".B {}", roff_escape(positional.name()));
            let _ = writeln!(out, "{}", roff_escape(&positional_detail(positional)));
        }
    }

    let flags: Vec<&Flag> = command
        .flags()
        .filter(|flag| !flag.is_deprecated() && !flag.is_hidden())
        .collect();
    if !flags.is_empty() {
        let _ = writeln!(out, ".SH OPTIONS");
        for flag in flags {
            let _ = writeln!(out, ".TP");
            let _ = writeln!(out, ".B {}", roff_escape(&flag_label(flag)));
            let _ = writeln!(out, "{}", roff_escape(&flag_description(flag)));
        }
    }

    let inherited: Vec<&Flag> = inherited
        .iter()
        .copied()
        .filter(|flag| !flag.is_deprecated() && !flag.is_hidden())
        .collect();
    if !inherited.is_empty() {
        let _ = writeln!(out, ".SH GLOBAL OPTIONS");
        for flag in inherited {
            let _ = writeln!(out, ".TP");
            let _ = writeln!(out, ".B {}", roff_escape(&flag_label(flag)));
            let _ = writeln!(out, "{}", roff_escape(&flag_description(flag)));
        }
    }

    out
}

/// Renders a YAML description for a command.
pub fn render_yaml(command: &Command) -> String {
    render_yaml_with_inherited(command, &[])
}

/// Renders a YAML description, listing persistent flags inherited from
/// ancestor commands under `inherited_options`.
pub fn render_yaml_with_inherited(command: &Command, inherited: &[&Flag]) -> String {
    render_yaml_inner(command, inherited, &command.usage())
}

fn render_yaml_inner(command: &Command, inherited: &[&Flag], usage: &str) -> String {
    let mut out = String::new();
    write_yaml_field(&mut out, 0, "name", command.name());
    if let Some(about) = command.about_text() {
        write_yaml_field(&mut out, 0, "synopsis", about);
    }
    if let Some(description) = command.long_about_text() {
        write_yaml_field(&mut out, 0, "description", description);
    }
    if let Some(version) = command.version_text() {
        write_yaml_field(&mut out, 0, "version", version);
    }
    write_yaml_field(&mut out, 0, "usage", usage);
    if let Some(example) = command.examples() {
        write_yaml_field(&mut out, 0, "example", example);
    }
    if !command.aliases().is_empty() {
        write_yaml_list(&mut out, 0, "aliases", command.aliases());
    }

    let positionals = command.positionals();
    if !positionals.is_empty() {
        let _ = writeln!(out, "arguments:");
        for positional in positionals {
            let _ = writeln!(out, "  - name: {}", yaml_quoted(positional.name()));
            write_yaml_bool(&mut out, 4, "required", positional.is_required());
            let _ = writeln!(out, "    min_values: {}", positional.min_values());
            if let Some(max) = positional.max_values() {
                let _ = writeln!(out, "    max_values: {max}");
            }
            if let Some(help) = positional.help_text() {
                write_yaml_field(&mut out, 4, "usage", help);
            }
            if !positional.possible_value_list().is_empty() {
                write_yaml_list(
                    &mut out,
                    4,
                    "possible_values",
                    positional.possible_value_list(),
                );
            }
        }
    }

    write_yaml_flags(&mut out, "options", command.flags());
    write_yaml_flags(&mut out, "inherited_options", inherited.iter().copied());

    let subcommands: Vec<&Command> = visible_subcommands(command).collect();
    if !subcommands.is_empty() {
        let _ = writeln!(out, "subcommands:");
        for subcommand in subcommands {
            let _ = writeln!(out, "  - name: {}", yaml_quoted(subcommand.name()));
            if let Some(about) = subcommand.about_text() {
                write_yaml_field(&mut out, 4, "synopsis", about);
            }
            if subcommand.is_deprecated() {
                write_yaml_bool(&mut out, 4, "deprecated", true);
            }
        }
    }

    out
}

fn write_yaml_flags<'a>(out: &mut String, key: &str, flags: impl IntoIterator<Item = &'a Flag>) {
    let flags: Vec<&Flag> = flags
        .into_iter()
        .filter(|flag| !flag.is_hidden() && !flag.is_deprecated())
        .collect();
    if flags.is_empty() {
        return;
    }

    let _ = writeln!(out, "{key}:");
    for flag in flags {
        let _ = writeln!(out, "  - name: {}", yaml_quoted(flag.name()));
        if !flag.aliases().is_empty() {
            write_yaml_list(out, 4, "aliases", flag.aliases());
        }
        if let Some(short) = flag.short_char() {
            write_yaml_field(out, 4, "shorthand", &short.to_string());
        }
        if let Some(help) = flag.help_text() {
            write_yaml_field(out, 4, "usage", help);
        }
        if let Some(value_name) = flag.value_name_text() {
            write_yaml_field(out, 4, "value_name", value_name);
        }
        if let Some(default) = flag.default_value_raw() {
            write_yaml_field(out, 4, "default_value", &default.to_string_lossy());
        }
        if let Some(env) = flag.env_var() {
            write_yaml_field(out, 4, "env", env);
        }
        if flag.is_required() {
            write_yaml_bool(out, 4, "required", true);
        }
        if flag.is_multiple() {
            write_yaml_bool(out, 4, "multiple", true);
        }
        if let Some(delimiter) = flag.delimiter() {
            write_yaml_field(out, 4, "value_delimiter", &delimiter.to_string());
        }
        if !flag.possible_value_list().is_empty() {
            write_yaml_list(out, 4, "possible_values", flag.possible_value_list());
        }
    }
}

fn write_yaml_field(out: &mut String, indent: usize, key: &str, value: &str) {
    let _ = writeln!(out, "{}{key}: {}", " ".repeat(indent), yaml_quoted(value));
}

fn write_yaml_bool(out: &mut String, indent: usize, key: &str, value: bool) {
    let _ = writeln!(out, "{}{key}: {value}", " ".repeat(indent));
}

fn write_yaml_list(out: &mut String, indent: usize, key: &str, values: &[String]) {
    let _ = writeln!(out, "{}{key}:", " ".repeat(indent));
    for value in values {
        let _ = writeln!(out, "{}  - {}", " ".repeat(indent), yaml_quoted(value));
    }
}

fn yaml_quoted(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 2);
    escaped.push('"');
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            other => escaped.push(other),
        }
    }
    escaped.push('"');
    escaped
}

/// Renders reStructuredText documentation for a command.
pub fn render_rest(command: &Command) -> String {
    render_rest_with_inherited(command, &[])
}

/// Renders reStructuredText documentation, listing persistent flags inherited
/// from ancestor commands under a `Global Options` section.
pub fn render_rest_with_inherited(command: &Command, inherited: &[&Flag]) -> String {
    render_rest_inner(command, inherited, &command.usage())
}

fn render_rest_inner(command: &Command, inherited: &[&Flag], usage: &str) -> String {
    let mut out = String::new();
    write_rest_heading(&mut out, command.name(), '=');

    if let Some(about) = command.about_text() {
        let _ = writeln!(out, "{about}");
        let _ = writeln!(out);
    }
    if let Some(description) = command.long_about_text() {
        let _ = writeln!(out, "{description}");
        let _ = writeln!(out);
    }
    let mut metadata = false;
    if let Some(version) = command.version_text() {
        let _ = writeln!(out, "Version: {version}");
        metadata = true;
    }
    if !command.aliases().is_empty() {
        let _ = writeln!(out, "Aliases: {}", command.aliases().join(", "));
        metadata = true;
    }
    if metadata {
        let _ = writeln!(out);
    }

    write_rest_heading(&mut out, "Synopsis", '-');
    write_rest_code_block(&mut out, usage);

    if let Some(example) = command.examples() {
        write_rest_heading(&mut out, "Examples", '-');
        write_rest_code_block(&mut out, example);
    }

    let subcommands: Vec<&Command> = visible_subcommands(command).collect();
    if !subcommands.is_empty() {
        write_rest_heading(&mut out, "Commands", '-');
        for subcommand in subcommands {
            let deprecated = if subcommand.is_deprecated() {
                " (deprecated)"
            } else {
                ""
            };
            match subcommand.about_text() {
                Some(about) if !about.is_empty() => {
                    let _ = writeln!(out, "* ``{}`` — {about}{deprecated}", subcommand.name());
                }
                _ => {
                    let _ = writeln!(out, "* ``{}``{deprecated}", subcommand.name());
                }
            }
        }
        let _ = writeln!(out);
    }

    if !command.positionals().is_empty() {
        write_rest_heading(&mut out, "Arguments", '-');
        for positional in command.positionals() {
            let _ = writeln!(out, "``{}``", positional.name());
            let detail = positional_detail(positional);
            if !detail.is_empty() {
                let _ = writeln!(out, "    {detail}");
            }
            let _ = writeln!(out);
        }
    }

    write_rest_flags(&mut out, "Options", command.flags());
    write_rest_flags(&mut out, "Global Options", inherited.iter().copied());

    out
}

fn write_rest_flags<'a>(out: &mut String, title: &str, flags: impl IntoIterator<Item = &'a Flag>) {
    let flags: Vec<&Flag> = flags
        .into_iter()
        .filter(|flag| !flag.is_hidden() && !flag.is_deprecated())
        .collect();
    if flags.is_empty() {
        return;
    }

    write_rest_heading(out, title, '-');
    for flag in flags {
        let _ = writeln!(out, "``{}``", flag_label(flag));
        let description = flag_description(flag);
        if !description.is_empty() {
            let _ = writeln!(out, "    {description}");
        }
        let _ = writeln!(out);
    }
}

fn write_rest_heading(out: &mut String, title: &str, underline: char) {
    let _ = writeln!(out, "{title}");
    let _ = writeln!(
        out,
        "{}",
        underline.to_string().repeat(title.chars().count().max(1))
    );
    let _ = writeln!(out);
}

fn write_rest_code_block(out: &mut String, code: &str) {
    let _ = writeln!(out, ".. code-block:: text");
    let _ = writeln!(out);
    for line in code.lines() {
        let _ = writeln!(out, "   {line}");
    }
    let _ = writeln!(out);
}

/// Writes Markdown files for a command and its visible subcommands.
///
/// Direct subcommands are written alongside the root page. Use
/// [`write_markdown_tree_nested`] when the tree contains same-named commands
/// under different parents.
pub fn write_markdown_tree(
    command: &Command,
    directory: impl AsRef<Path>,
) -> std::io::Result<Vec<PathBuf>> {
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;

    let mut written = Vec::new();
    let command_path = vec![command.name().to_owned()];
    write_markdown_recursive(
        command,
        command,
        directory,
        &command_path,
        &[],
        &mut written,
    )?;
    Ok(written)
}

/// Writes Markdown files using a hierarchical layout.
///
/// The root page and its direct subcommands are written to `directory`.
/// Deeper descendants are written into a directory named after their parent,
/// so same-named commands under different parents do not overwrite each
/// other.
pub fn write_markdown_tree_nested(
    command: &Command,
    directory: impl AsRef<Path>,
) -> std::io::Result<Vec<PathBuf>> {
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;

    let mut written = Vec::new();
    let command_path = vec![command.name().to_owned()];
    write_markdown_nested(
        command,
        command,
        directory,
        &command_path,
        "",
        true,
        &[],
        &mut written,
    )?;
    Ok(written)
}

/// Writes man pages for a command and its visible subcommands.
///
/// Direct subcommands are written alongside the root page. Use
/// [`write_man_tree_nested`] when the tree contains same-named commands under
/// different parents.
pub fn write_man_tree(
    command: &Command,
    directory: impl AsRef<Path>,
) -> std::io::Result<Vec<PathBuf>> {
    write_man_tree_with_options(command, directory, &ManOptions::default())
}

/// Writes man pages with custom header options.
pub fn write_man_tree_with_options(
    command: &Command,
    directory: impl AsRef<Path>,
    options: &ManOptions,
) -> std::io::Result<Vec<PathBuf>> {
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;

    let mut written = Vec::new();
    let command_path = vec![command.name().to_owned()];
    write_man_recursive(
        command,
        command,
        directory,
        &command_path,
        &[],
        options,
        &mut written,
    )?;
    Ok(written)
}

/// Writes man pages using a hierarchical layout.
///
/// The root page and its direct subcommands are written to `directory`.
/// Deeper descendants are written into a directory named after their parent,
/// so same-named commands under different parents do not overwrite each
/// other.
pub fn write_man_tree_nested(
    command: &Command,
    directory: impl AsRef<Path>,
) -> std::io::Result<Vec<PathBuf>> {
    write_man_tree_nested_with_options(command, directory, &ManOptions::default())
}

/// Writes nested man pages with custom header options.
pub fn write_man_tree_nested_with_options(
    command: &Command,
    directory: impl AsRef<Path>,
    options: &ManOptions,
) -> std::io::Result<Vec<PathBuf>> {
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;

    let mut written = Vec::new();
    let command_path = vec![command.name().to_owned()];
    write_man_nested(
        command,
        command,
        directory,
        &command_path,
        true,
        &[],
        options,
        &mut written,
    )?;
    Ok(written)
}

/// Writes YAML files for a command and its visible subcommands.
///
/// Direct subcommands are written alongside the root file. Use
/// [`write_yaml_tree_nested`] when the tree contains same-named commands under
/// different parents.
pub fn write_yaml_tree(
    command: &Command,
    directory: impl AsRef<Path>,
) -> std::io::Result<Vec<PathBuf>> {
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;

    let mut written = Vec::new();
    let command_path = vec![command.name().to_owned()];
    write_yaml_recursive(
        command,
        command,
        directory,
        &command_path,
        &[],
        &mut written,
    )?;
    Ok(written)
}

/// Writes YAML files using a hierarchical layout.
///
/// The root file and its direct subcommands are written to `directory`. Deeper
/// descendants are written into a directory named after their parent, so
/// same-named commands under different parents do not overwrite each other.
pub fn write_yaml_tree_nested(
    command: &Command,
    directory: impl AsRef<Path>,
) -> std::io::Result<Vec<PathBuf>> {
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;

    let mut written = Vec::new();
    let command_path = vec![command.name().to_owned()];
    write_yaml_nested(
        command,
        command,
        directory,
        &command_path,
        true,
        &[],
        &mut written,
    )?;
    Ok(written)
}

fn write_yaml_recursive(
    root: &Command,
    command: &Command,
    directory: &Path,
    command_path: &[String],
    inherited: &[&Flag],
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let usage = root
        .usage_for_path(command_path)
        .unwrap_or_else(|| command.usage());
    let path = directory.join(format!("{}.yaml", command.name()));
    fs::write(&path, render_yaml_inner(command, inherited, &usage))?;
    written.push(path);

    let mut child_inherited: Vec<&Flag> = inherited.to_vec();
    child_inherited.extend(command.persistent_flags());
    for subcommand in visible_subcommands(command) {
        let mut child_path = command_path.to_vec();
        child_path.push(subcommand.name().to_owned());
        write_yaml_recursive(
            root,
            subcommand,
            directory,
            &child_path,
            &child_inherited,
            written,
        )?;
    }
    Ok(())
}

fn write_yaml_nested(
    root: &Command,
    command: &Command,
    file_directory: &Path,
    command_path: &[String],
    is_root: bool,
    inherited: &[&Flag],
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let usage = root
        .usage_for_path(command_path)
        .unwrap_or_else(|| command.usage());
    let path = file_directory.join(format!("{}.yaml", command.name()));
    fs::write(&path, render_yaml_inner(command, inherited, &usage))?;
    written.push(path);

    let child_directory = if is_root {
        file_directory.to_path_buf()
    } else {
        file_directory.join(command.name())
    };
    let mut child_inherited: Vec<&Flag> = inherited.to_vec();
    child_inherited.extend(command.persistent_flags());
    let children: Vec<&Command> = visible_subcommands(command).collect();
    if !children.is_empty() {
        fs::create_dir_all(&child_directory)?;
    }
    for child in children {
        let mut child_path = command_path.to_vec();
        child_path.push(child.name().to_owned());
        write_yaml_nested(
            root,
            child,
            &child_directory,
            &child_path,
            false,
            &child_inherited,
            written,
        )?;
    }
    Ok(())
}

/// Writes reStructuredText files for a command and its visible subcommands.
///
/// Direct subcommands are written alongside the root file. Use
/// [`write_rest_tree_nested`] when the tree contains same-named commands under
/// different parents.
pub fn write_rest_tree(
    command: &Command,
    directory: impl AsRef<Path>,
) -> std::io::Result<Vec<PathBuf>> {
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;

    let mut written = Vec::new();
    let command_path = vec![command.name().to_owned()];
    write_rest_recursive(
        command,
        command,
        directory,
        &command_path,
        &[],
        &mut written,
    )?;
    Ok(written)
}

/// Writes reStructuredText files using a hierarchical layout.
///
/// The root file and its direct subcommands are written to `directory`. Deeper
/// descendants are written into a directory named after their parent, so
/// same-named commands under different parents do not overwrite each other.
pub fn write_rest_tree_nested(
    command: &Command,
    directory: impl AsRef<Path>,
) -> std::io::Result<Vec<PathBuf>> {
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;

    let mut written = Vec::new();
    let command_path = vec![command.name().to_owned()];
    write_rest_nested(
        command,
        command,
        directory,
        &command_path,
        true,
        &[],
        &mut written,
    )?;
    Ok(written)
}

fn write_rest_recursive(
    root: &Command,
    command: &Command,
    directory: &Path,
    command_path: &[String],
    inherited: &[&Flag],
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let usage = root
        .usage_for_path(command_path)
        .unwrap_or_else(|| command.usage());
    let path = directory.join(format!("{}.rst", command.name()));
    fs::write(&path, render_rest_inner(command, inherited, &usage))?;
    written.push(path);

    let mut child_inherited: Vec<&Flag> = inherited.to_vec();
    child_inherited.extend(command.persistent_flags());
    for subcommand in visible_subcommands(command) {
        let mut child_path = command_path.to_vec();
        child_path.push(subcommand.name().to_owned());
        write_rest_recursive(
            root,
            subcommand,
            directory,
            &child_path,
            &child_inherited,
            written,
        )?;
    }
    Ok(())
}

fn write_rest_nested(
    root: &Command,
    command: &Command,
    file_directory: &Path,
    command_path: &[String],
    is_root: bool,
    inherited: &[&Flag],
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let usage = root
        .usage_for_path(command_path)
        .unwrap_or_else(|| command.usage());
    let path = file_directory.join(format!("{}.rst", command.name()));
    fs::write(&path, render_rest_inner(command, inherited, &usage))?;
    written.push(path);

    let child_directory = if is_root {
        file_directory.to_path_buf()
    } else {
        file_directory.join(command.name())
    };
    let mut child_inherited: Vec<&Flag> = inherited.to_vec();
    child_inherited.extend(command.persistent_flags());
    let children: Vec<&Command> = visible_subcommands(command).collect();
    if !children.is_empty() {
        fs::create_dir_all(&child_directory)?;
    }
    for child in children {
        let mut child_path = command_path.to_vec();
        child_path.push(child.name().to_owned());
        write_rest_nested(
            root,
            child,
            &child_directory,
            &child_path,
            false,
            &child_inherited,
            written,
        )?;
    }
    Ok(())
}

fn write_markdown_recursive(
    root: &Command,
    command: &Command,
    directory: &Path,
    command_path: &[String],
    inherited: &[&Flag],
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let usage = root
        .usage_for_path(command_path)
        .unwrap_or_else(|| command.usage());
    let path = directory.join(format!("{}.md", command.name()));
    fs::write(
        &path,
        render_markdown_with_links(command, inherited, "", &usage),
    )?;
    written.push(path);

    let mut child_inherited: Vec<&Flag> = inherited.to_vec();
    child_inherited.extend(command.persistent_flags());
    for subcommand in visible_subcommands(command) {
        let mut child_path = command_path.to_vec();
        child_path.push(subcommand.name().to_owned());
        write_markdown_recursive(
            root,
            subcommand,
            directory,
            &child_path,
            &child_inherited,
            written,
        )?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn write_man_recursive(
    root: &Command,
    command: &Command,
    directory: &Path,
    command_path: &[String],
    inherited: &[&Flag],
    options: &ManOptions,
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let usage = root
        .usage_for_path(command_path)
        .unwrap_or_else(|| command.usage());
    let path = directory.join(format!("{}.{}", command.name(), options.section_suffix()));
    fs::write(&path, render_man_inner(command, inherited, &usage, options))?;
    written.push(path);

    let mut child_inherited: Vec<&Flag> = inherited.to_vec();
    child_inherited.extend(command.persistent_flags());
    for subcommand in visible_subcommands(command) {
        let mut child_path = command_path.to_vec();
        child_path.push(subcommand.name().to_owned());
        write_man_recursive(
            root,
            subcommand,
            directory,
            &child_path,
            &child_inherited,
            options,
            written,
        )?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn write_markdown_nested(
    root: &Command,
    command: &Command,
    file_directory: &Path,
    command_path: &[String],
    url_prefix: &str,
    is_root: bool,
    inherited: &[&Flag],
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let usage = root
        .usage_for_path(command_path)
        .unwrap_or_else(|| command.usage());
    let link_base = if is_root {
        String::new()
    } else {
        format!("{url_prefix}{}/", command.name())
    };
    let path = file_directory.join(format!("{}.md", command.name()));
    fs::write(
        &path,
        render_markdown_with_links(command, inherited, &link_base, &usage),
    )?;
    written.push(path);

    let child_directory = if is_root {
        file_directory.to_path_buf()
    } else {
        file_directory.join(command.name())
    };
    let mut child_inherited: Vec<&Flag> = inherited.to_vec();
    child_inherited.extend(command.persistent_flags());
    let children: Vec<&Command> = visible_subcommands(command).collect();
    if !children.is_empty() {
        fs::create_dir_all(&child_directory)?;
    }
    for child in children {
        let mut child_path = command_path.to_vec();
        child_path.push(child.name().to_owned());
        write_markdown_nested(
            root,
            child,
            &child_directory,
            &child_path,
            &link_base,
            false,
            &child_inherited,
            written,
        )?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn write_man_nested(
    root: &Command,
    command: &Command,
    file_directory: &Path,
    command_path: &[String],
    is_root: bool,
    inherited: &[&Flag],
    options: &ManOptions,
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let usage = root
        .usage_for_path(command_path)
        .unwrap_or_else(|| command.usage());
    let path = file_directory.join(format!("{}.{}", command.name(), options.section_suffix()));
    fs::write(&path, render_man_inner(command, inherited, &usage, options))?;
    written.push(path);

    let child_directory = if is_root {
        file_directory.to_path_buf()
    } else {
        file_directory.join(command.name())
    };
    let mut child_inherited: Vec<&Flag> = inherited.to_vec();
    child_inherited.extend(command.persistent_flags());
    let children: Vec<&Command> = visible_subcommands(command).collect();
    if !children.is_empty() {
        fs::create_dir_all(&child_directory)?;
    }
    for child in children {
        let mut child_path = command_path.to_vec();
        child_path.push(child.name().to_owned());
        write_man_nested(
            root,
            child,
            &child_directory,
            &child_path,
            false,
            &child_inherited,
            options,
            written,
        )?;
    }
    Ok(())
}

fn visible_subcommands(command: &Command) -> impl Iterator<Item = &Command> {
    command
        .subcommands()
        .iter()
        .filter(|subcommand| !subcommand.is_hidden())
}

fn flag_label(flag: &Flag) -> String {
    let mut label = match flag.short_char() {
        Some(short) => format!("-{short}, --{}", flag.name()),
        None => format!("--{}", flag.name()),
    };
    if flag.takes_value() {
        let value_name = flag.value_name_text().unwrap_or(flag.name());
        if flag.requires_equals() {
            if flag.default_missing_value_raw().is_some() {
                label.push_str(&format!("[=<{value_name}>]"));
            } else {
                label.push_str(&format!("=<{value_name}>"));
            }
        } else if flag.default_missing_value_raw().is_some() {
            label.push_str(&format!("[=<{value_name}>]"));
        } else {
            label.push_str(&format!(" <{value_name}>"));
        }
    }
    label
}

fn flag_description(flag: &Flag) -> String {
    let mut description = flag.help_text().unwrap_or("").to_owned();

    if flag.is_required() {
        push_detail(&mut description, "(required)");
    }
    if !flag.hides_default_value()
        && let Some(default) = flag.default_value_raw()
    {
        push_detail(
            &mut description,
            &format!("[default: {}]", default.to_string_lossy()),
        );
    }
    if !flag.hides_env()
        && let Some(env) = flag.env_var()
    {
        push_detail(&mut description, &format!("[env: {env}]"));
    }
    if !flag.hides_aliases() && !flag.aliases().is_empty() {
        push_detail(
            &mut description,
            &format!("[aliases: {}]", flag.aliases().join(", ")),
        );
    }
    if !flag.hides_possible_values() && !flag.possible_value_list().is_empty() {
        push_detail(
            &mut description,
            &format!(
                "[possible values: {}]",
                flag.possible_value_list().join(", ")
            ),
        );
    }

    description
}

fn positional_detail(positional: &Positional) -> String {
    let mut parts = Vec::new();
    if let Some(help) = positional.help_text() {
        parts.push(help.to_owned());
    }
    let minimum = positional.min_values();

    match positional.max_values() {
        Some(1) => {}
        Some(maximum) if maximum == minimum => {
            parts.push(format!("exactly {maximum} values"));
        }
        Some(maximum) => {
            parts.push(format!("{minimum} to {maximum} values"));
        }
        None => {
            parts.push(format!("{minimum} or more values"));
        }
    }

    if !positional.possible_value_list().is_empty() {
        parts.push(format!(
            "[possible values: {}]",
            positional.possible_value_list().join(", ")
        ));
    }

    parts.join(" ")
}

fn push_detail(description: &mut String, detail: &str) {
    if !description.is_empty() {
        description.push(' ');
    }
    description.push_str(detail);
}

fn markdown_escape(text: &str) -> String {
    text.replace('\r', "")
        .replace('\n', "<br>")
        .replace('|', "\\|")
}

fn roff_escape(text: &str) -> String {
    text.split('\n')
        .map(|line| {
            let line = line.strip_suffix('\r').unwrap_or(line);
            let escaped = line.replace('\\', "\\\\").replace('-', "\\-");
            if escaped.starts_with('.') || escaped.starts_with('\'') {
                format!("\\&{escaped}")
            } else {
                escaped
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
