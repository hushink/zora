//! Project scaffolding for zora command-line applications.

#![deny(missing_docs)]
#![deny(unsafe_code)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

const CARGO_DERIVE: &str = include_str!("templates/cargo_derive.toml.tpl");
const CARGO_BUILDER: &str = include_str!("templates/cargo_builder.toml.tpl");
const MAIN_DERIVE: &str = include_str!("templates/main_derive.rs.tpl");
const MAIN_BUILDER: &str = include_str!("templates/main_builder.rs.tpl");
const README: &str = include_str!("templates/README.md.tpl");
const GITIGNORE: &str = include_str!("templates/gitignore.tpl");

/// Options for scaffolding a new project.
#[derive(Debug, Clone, Copy, Default)]
pub struct NewOptions {
    /// Generate a builder-style example instead of a derive-based one.
    pub builder: bool,
    /// Initialize a git repository in the new project.
    pub git: bool,
}

/// Optional package metadata written into the generated project.
#[derive(Debug, Clone, Default)]
pub struct ProjectMetadata {
    /// A short description used in `Cargo.toml` and as the application's about text.
    pub description: Option<String>,
    /// The package author written to `Cargo.toml`.
    pub author: Option<String>,
    /// The SPDX license identifier written to `Cargo.toml`.
    pub license: Option<String>,
}

/// Creates a new project in `parent/name`.
pub fn create_project(name: &str, parent: &Path, options: &NewOptions) -> std::io::Result<PathBuf> {
    create_project_with_metadata(name, parent, options, &ProjectMetadata::default())
}

/// Creates a new project in `parent/name` with package metadata.
pub fn create_project_with_metadata(
    name: &str,
    parent: &Path,
    options: &NewOptions,
    metadata: &ProjectMetadata,
) -> std::io::Result<PathBuf> {
    validate_name(name)?;

    let directory = parent.join(name);
    if directory.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("directory '{}' already exists", directory.display()),
        ));
    }

    fs::create_dir_all(directory.join("src"))?;

    let result = write_project(name, &directory, options, metadata);
    if result.is_err() {
        let _ = fs::remove_dir_all(&directory);
        return result.map(|()| directory);
    }

    if options.git {
        git_init(&directory)?;
    }

    Ok(directory)
}

fn write_project(
    name: &str,
    directory: &Path,
    options: &NewOptions,
    metadata: &ProjectMetadata,
) -> io::Result<()> {
    let cargo = if options.builder {
        CARGO_BUILDER
    } else {
        CARGO_DERIVE
    };
    let main = if options.builder {
        MAIN_BUILDER
    } else {
        MAIN_DERIVE
    };
    let release_line = zora_release_line();
    let about = metadata
        .description
        .clone()
        .unwrap_or_else(|| format!("{name} command-line application"));

    fs::write(
        directory.join("Cargo.toml"),
        cargo
            .replace("__NAME__", name)
            .replace("__ZORA_VERSION__", release_line)
            .replace("__PACKAGE_METADATA__", &package_metadata(metadata)),
    )?;
    fs::write(
        directory.join("src/main.rs"),
        main.replace("__NAME__", name)
            .replace("__ABOUT__", &rust_string_escape(&about)),
    )?;
    fs::write(
        directory.join("README.md"),
        README.replace("__NAME__", name),
    )?;
    fs::write(directory.join(".gitignore"), GITIGNORE)?;
    Ok(())
}

fn package_metadata(metadata: &ProjectMetadata) -> String {
    let mut lines = Vec::new();
    if let Some(description) = &metadata.description {
        lines.push(format!("description = {}", quoted(description)));
    }
    if let Some(author) = &metadata.author {
        lines.push(format!("authors = [{}]", quoted(author)));
    }
    if let Some(license) = &metadata.license {
        lines.push(format!("license = {}", quoted(license)));
    }

    if lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", lines.join("\n"))
    }
}

fn quoted(value: &str) -> String {
    format!("\"{}\"", rust_string_escape(value))
}

fn rust_string_escape(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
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
    escaped
}

fn zora_release_line() -> &'static str {
    let version = env!("CARGO_PKG_VERSION");
    version.rsplit_once('.').map_or(version, |(line, _)| line)
}

fn validate_name(name: &str) -> io::Result<()> {
    let valid = name
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && name.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        });

    if valid {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("invalid project name '{name}'"),
        ))
    }
}

fn git_init(directory: &Path) -> io::Result<()> {
    let output = Command::new("git")
        .arg("init")
        .arg("--quiet")
        .current_dir(directory)
        .output()?;

    if output.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "git init failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}
