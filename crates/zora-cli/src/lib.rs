//! Project scaffolding for zora command-line applications.

#![deny(missing_docs)]
#![deny(unsafe_code)]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const ADD_MARKER: &str = "// zora:add-commands";
const CARGO_DERIVE: &str = include_str!("templates/cargo_derive.toml.tpl");
const CARGO_BUILDER: &str = include_str!("templates/cargo_builder.toml.tpl");
const MAIN_DERIVE: &str = include_str!("templates/main_derive.rs.tpl");
const MAIN_BUILDER: &str = include_str!("templates/main_builder.rs.tpl");
const README: &str = include_str!("templates/README.md.tpl");
const GITIGNORE: &str = include_str!("templates/gitignore.tpl");
const GITHUB_CI: &str = include_str!("templates/github_ci.yml.tpl");
const MIT_LICENSE: &str = include_str!("templates/mit_license.txt.tpl");
const APACHE_LICENSE: &str = include_str!("templates/apache_license.txt.tpl");

/// Options for scaffolding a new project.
#[derive(Debug, Clone, Copy, Default)]
pub struct NewOptions {
    /// Generate a builder-style example instead of a derive-based one.
    pub builder: bool,
    /// Initialize a git repository in the new project.
    pub git: bool,
}

/// Optional project templates.
#[derive(Debug, Clone, Copy, Default)]
pub struct ProjectTemplates {
    /// Generate a GitHub Actions CI workflow.
    pub ci: bool,
}

/// Options for adding a command to an existing project.
#[derive(Debug, Clone, Default)]
pub struct AddOptions {
    /// Description shown in help output.
    pub about: Option<String>,
}

/// Adds a root-level command to an existing zora project.
///
/// Returns the path to the updated `src/main.rs`.
pub fn add_command(name: &str, directory: &Path, options: &AddOptions) -> std::io::Result<PathBuf> {
    if name.contains(':') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "nested command paths are not supported",
        ));
    }
    add_command_path(&[name.to_owned()], directory, options)
}

/// Adds a command at a path such as `["deploy", "status"]`.
///
/// Paths may contain at most one parent; deeper paths are rejected.
/// Returns the path to the updated `src/main.rs`.
pub fn add_command_path(
    path: &[String],
    directory: &Path,
    options: &AddOptions,
) -> std::io::Result<PathBuf> {
    if path.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "command path cannot be empty",
        ));
    }
    for name in path {
        validate_command_name(name)?;
    }
    if path.len() > 2 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "command paths deeper than one parent are not supported",
        ));
    }

    let leaf = path.last().expect("path is not empty");
    let parent = path.len().checked_sub(2).map(|index| &path[index]);
    let main_path = directory.join("src/main.rs");
    if !main_path.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "{} not found; run this inside a zora project",
                main_path.display()
            ),
        ));
    }
    let mut source = fs::read_to_string(&main_path)?;

    let escaped_leaf = rust_string_escape(leaf);
    if source.contains(&format!("Command::new(\"{escaped_leaf}\")")) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("project already defines command '{leaf}'"),
        ));
    }

    let Some(marker) = source.find(ADD_MARKER) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("src/main.rs does not contain the {ADD_MARKER} marker"),
        ));
    };
    let after_marker = marker + ADD_MARKER.len();
    let run_offset = after_marker
        + source[after_marker..].find(".run()").ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "src/main.rs does not contain a .run() call after the marker",
            )
        })?;
    let insertion_at = source[..run_offset]
        .rfind('\n')
        .map_or(0, |offset| offset + 1);
    let about = options
        .about
        .clone()
        .unwrap_or_else(|| format!("{leaf} command"));
    let escaped_about = rust_string_escape(&about);
    let insertion = match parent {
        Some(parent) => {
            let escaped_parent = rust_string_escape(parent);
            format!(
                "        .configure_subcommand(\"{escaped_parent}\", |command| {{\n            command.subcommand(\n                zora::Command::new(\"{escaped_leaf}\")\n                    .about(\"{escaped_about}\")\n                    .action(|_ctx| {{\n                        println!(\"{escaped_leaf}\");\n                        Ok(())\n                    }}),\n            )\n        }})\n"
            )
        }
        None => format!(
            "        .subcommand(\n            zora::Command::new(\"{escaped_leaf}\")\n                .about(\"{escaped_about}\")\n                .action(|_ctx| {{\n                    println!(\"{escaped_leaf}\");\n                    Ok(())\n                }}),\n        )\n"
        ),
    };
    source.insert_str(insertion_at, &insertion);
    fs::write(&main_path, source)?;
    Ok(main_path)
}

fn validate_command_name(name: &str) -> io::Result<()> {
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
            format!("invalid command name '{name}'"),
        ))
    }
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

/// A file that scaffolding would create.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectFile {
    path: PathBuf,
    contents: String,
}

impl ProjectFile {
    /// Returns the file path relative to the project directory.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Returns the file contents.
    pub fn contents(&self) -> &str {
        &self.contents
    }
}

/// The files a scaffolding operation would create.
#[derive(Debug, Clone)]
pub struct ProjectPlan {
    directory: PathBuf,
    files: Vec<ProjectFile>,
}

impl ProjectPlan {
    /// Returns the project directory.
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Returns the planned files.
    pub fn files(&self) -> &[ProjectFile] {
        &self.files
    }
}

/// Plans a new project without creating any files.
pub fn plan_project(
    name: &str,
    parent: &Path,
    options: &NewOptions,
    metadata: &ProjectMetadata,
) -> std::io::Result<ProjectPlan> {
    plan_project_with_templates(
        name,
        parent,
        options,
        metadata,
        &ProjectTemplates::default(),
    )
}

/// Plans a new project with optional templates without creating any files.
pub fn plan_project_with_templates(
    name: &str,
    parent: &Path,
    options: &NewOptions,
    metadata: &ProjectMetadata,
    templates: &ProjectTemplates,
) -> std::io::Result<ProjectPlan> {
    let directory = project_directory(name, parent)?;
    Ok(ProjectPlan {
        directory,
        files: project_files(name, options, metadata, templates),
    })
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
    create_project_with_templates(
        name,
        parent,
        options,
        metadata,
        &ProjectTemplates::default(),
    )
}

/// Creates a new project in `parent/name` with package metadata and templates.
pub fn create_project_with_templates(
    name: &str,
    parent: &Path,
    options: &NewOptions,
    metadata: &ProjectMetadata,
    templates: &ProjectTemplates,
) -> std::io::Result<PathBuf> {
    let directory = project_directory(name, parent)?;

    fs::create_dir_all(directory.join("src"))?;

    let result = write_project(name, &directory, options, metadata, templates);
    if result.is_err() {
        let _ = fs::remove_dir_all(&directory);
        return result.map(|()| directory);
    }

    if options.git {
        git_init(&directory)?;
    }

    Ok(directory)
}

fn project_directory(name: &str, parent: &Path) -> io::Result<PathBuf> {
    validate_name(name)?;

    let directory = parent.join(name);
    if directory.exists() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("directory '{}' already exists", directory.display()),
        ));
    }
    Ok(directory)
}

fn write_project(
    name: &str,
    directory: &Path,
    options: &NewOptions,
    metadata: &ProjectMetadata,
    templates: &ProjectTemplates,
) -> io::Result<()> {
    for file in project_files(name, options, metadata, templates) {
        let path = directory.join(file.path());
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, file.contents)?;
    }
    Ok(())
}

fn project_files(
    name: &str,
    options: &NewOptions,
    metadata: &ProjectMetadata,
    templates: &ProjectTemplates,
) -> Vec<ProjectFile> {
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

    let mut files = vec![
        ProjectFile {
            path: PathBuf::from("Cargo.toml"),
            contents: cargo
                .replace("__NAME__", name)
                .replace("__ZORA_VERSION__", release_line)
                .replace("__PACKAGE_METADATA__", &package_metadata(metadata)),
        },
        ProjectFile {
            path: PathBuf::from("src/main.rs"),
            contents: main
                .replace("__NAME__", name)
                .replace("__ABOUT__", &rust_string_escape(&about)),
        },
        ProjectFile {
            path: PathBuf::from("README.md"),
            contents: README.replace("__NAME__", name),
        },
        ProjectFile {
            path: PathBuf::from(".gitignore"),
            contents: GITIGNORE.to_owned(),
        },
    ];

    if let Some(license) = &metadata.license {
        match license.to_ascii_lowercase().as_str() {
            "mit" => {
                let holder = metadata.author.as_deref().unwrap_or(name);
                files.push(ProjectFile {
                    path: PathBuf::from("LICENSE"),
                    contents: MIT_LICENSE
                        .replace(
                            "__YEAR__",
                            &utc_year_from_days(current_utc_days()).to_string(),
                        )
                        .replace("__HOLDER__", holder),
                });
            }
            "apache-2.0" => {
                files.push(ProjectFile {
                    path: PathBuf::from("LICENSE"),
                    contents: APACHE_LICENSE.to_owned(),
                });
            }
            _ => {}
        }
    }

    if templates.ci {
        files.push(ProjectFile {
            path: PathBuf::from(".github/workflows/ci.yml"),
            contents: GITHUB_CI.to_owned(),
        });
    }

    files
}

fn current_utc_days() -> i64 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs());
    (seconds / 86_400) as i64
}

fn utc_year_from_days(days: i64) -> i64 {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    year + if month <= 2 { 1 } else { 0 }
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

#[cfg(test)]
mod tests {
    use super::utc_year_from_days;

    #[test]
    fn computes_civil_years_from_unix_days() {
        assert_eq!(utc_year_from_days(0), 1970);
        assert_eq!(utc_year_from_days(19_723), 2024);
        assert_eq!(utc_year_from_days(20_000), 2024);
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
