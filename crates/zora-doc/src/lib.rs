//! Documentation generation for zora command-line applications.

#![deny(missing_docs)]
#![deny(unsafe_code)]

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use zora::{Command, Flag, Positional};

/// Renders Markdown documentation for a command.
pub fn render_markdown(command: &Command) -> String {
    render_markdown_with_inherited(command, &[])
}

/// Renders Markdown documentation for a command, listing persistent flags
/// inherited from ancestor commands under a `Global Flags` section.
pub fn render_markdown_with_inherited(command: &Command, inherited: &[&Flag]) -> String {
    render_markdown_with_links(command, inherited, "")
}

fn render_markdown_with_links(command: &Command, inherited: &[&Flag], link_base: &str) -> String {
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
    let _ = writeln!(out, "{}", command.usage());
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
                positional.name(),
                positional_detail(positional)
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
                flag_label(flag),
                flag_description(flag)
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
                flag_label(flag),
                flag_description(flag)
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

/// Renders a man page for a command, listing persistent flags inherited from
/// ancestor commands under a `GLOBAL OPTIONS` section.
pub fn render_man_with_inherited(command: &Command, inherited: &[&Flag]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, ".TH {} 1", command.name().to_uppercase());
    let _ = writeln!(out, ".SH NAME");
    let _ = writeln!(
        out,
        "{} \\- {}",
        roff_escape(command.name()),
        roff_escape(command.about_text().unwrap_or(""))
    );

    let _ = writeln!(out, ".SH SYNOPSIS");
    let _ = writeln!(out, ".B {}", roff_escape(command.name()));
    let usage = command.usage();
    let rest = usage
        .strip_prefix(command.name())
        .unwrap_or(&usage)
        .trim_start();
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

    let subcommands: Vec<&Command> = visible_subcommands(command).collect();
    if !subcommands.is_empty() {
        let _ = writeln!(out, ".SH COMMANDS");
        for subcommand in subcommands {
            let _ = writeln!(out, ".TP");
            let _ = writeln!(out, ".B {}", roff_escape(subcommand.name()));
            let _ = writeln!(
                out,
                "{}",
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
    write_markdown_recursive(command, directory, &[], &mut written)?;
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
    write_markdown_nested(command, directory, "", true, &[], &mut written)?;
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
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;

    let mut written = Vec::new();
    write_man_recursive(command, directory, &[], &mut written)?;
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
    let directory = directory.as_ref();
    fs::create_dir_all(directory)?;

    let mut written = Vec::new();
    write_man_nested(command, directory, true, &[], &mut written)?;
    Ok(written)
}

fn write_markdown_recursive(
    command: &Command,
    directory: &Path,
    inherited: &[&Flag],
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let path = directory.join(format!("{}.md", command.name()));
    fs::write(&path, render_markdown_with_inherited(command, inherited))?;
    written.push(path);

    let mut child_inherited: Vec<&Flag> = inherited.to_vec();
    child_inherited.extend(command.persistent_flags());
    for subcommand in visible_subcommands(command) {
        write_markdown_recursive(subcommand, directory, &child_inherited, written)?;
    }
    Ok(())
}

fn write_man_recursive(
    command: &Command,
    directory: &Path,
    inherited: &[&Flag],
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let path = directory.join(format!("{}.1", command.name()));
    fs::write(&path, render_man_with_inherited(command, inherited))?;
    written.push(path);

    let mut child_inherited: Vec<&Flag> = inherited.to_vec();
    child_inherited.extend(command.persistent_flags());
    for subcommand in visible_subcommands(command) {
        write_man_recursive(subcommand, directory, &child_inherited, written)?;
    }
    Ok(())
}

fn write_markdown_nested(
    command: &Command,
    file_directory: &Path,
    url_prefix: &str,
    is_root: bool,
    inherited: &[&Flag],
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let link_base = if is_root {
        String::new()
    } else {
        format!("{url_prefix}{}/", command.name())
    };
    let path = file_directory.join(format!("{}.md", command.name()));
    fs::write(
        &path,
        render_markdown_with_links(command, inherited, &link_base),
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
        write_markdown_nested(
            child,
            &child_directory,
            &link_base,
            false,
            &child_inherited,
            written,
        )?;
    }
    Ok(())
}

fn write_man_nested(
    command: &Command,
    file_directory: &Path,
    is_root: bool,
    inherited: &[&Flag],
    written: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    let path = file_directory.join(format!("{}.1", command.name()));
    fs::write(&path, render_man_with_inherited(command, inherited))?;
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
        write_man_nested(child, &child_directory, false, &child_inherited, written)?;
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
        label.push_str(&format!(" <{value_name}>"));
    }
    label
}

fn flag_description(flag: &Flag) -> String {
    let mut description = flag.help_text().unwrap_or("").to_owned();

    if flag.is_required() {
        push_detail(&mut description, "(required)");
    }
    if let Some(default) = flag.default_value_raw() {
        push_detail(
            &mut description,
            &format!("[default: {}]", default.to_string_lossy()),
        );
    }
    if !flag.possible_value_list().is_empty() {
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

fn roff_escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('-', "\\-")
}
