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

/// Creates a new project in `parent/name`.
pub fn create_project(name: &str, parent: &Path, options: &NewOptions) -> std::io::Result<PathBuf> {
    validate_name(name)?;

    let directory = parent.join(name);
    if directory.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("directory '{}' already exists", directory.display()),
        ));
    }

    fs::create_dir_all(directory.join("src"))?;

    let result = write_project(name, &directory, options);
    if result.is_err() {
        let _ = fs::remove_dir_all(&directory);
        return result.map(|()| directory);
    }

    if options.git {
        git_init(&directory)?;
    }

    Ok(directory)
}

fn write_project(name: &str, directory: &Path, options: &NewOptions) -> io::Result<()> {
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

    fs::write(
        directory.join("Cargo.toml"),
        cargo.replace("__NAME__", name),
    )?;
    fs::write(
        directory.join("src/main.rs"),
        main.replace("__NAME__", name),
    )?;
    fs::write(
        directory.join("README.md"),
        README.replace("__NAME__", name),
    )?;
    fs::write(directory.join(".gitignore"), GITIGNORE)?;
    Ok(())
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
