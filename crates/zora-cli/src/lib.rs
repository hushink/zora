//! Project scaffolding for zora command-line applications.

#![deny(missing_docs)]
#![deny(unsafe_code)]

use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use syn::visit::Visit;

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
const BSD_2_CLAUSE_LICENSE: &str = include_str!("templates/bsd_2_clause.txt.tpl");
const BSD_3_CLAUSE_LICENSE: &str = include_str!("templates/bsd_3_clause.txt.tpl");
const ISC_LICENSE: &str = include_str!("templates/isc.txt.tpl");
const ZLIB_LICENSE: &str = include_str!("templates/zlib.txt.tpl");
const UNLICENSE: &str = include_str!("templates/unlicense.txt.tpl");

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
/// Every parent in the path must already exist. Returns the path to the
/// updated `src/main.rs`.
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

    let leaf = path.last().expect("path is not empty");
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

    let path_key = path.join(":");
    let command_index = command_index(&source)?;
    if command_index.contains(&path_key) {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("project already defines command '{path_key}'"),
        ));
    }
    for depth in 1..path.len() {
        let parent = path[..depth].join(":");
        if !command_index.contains(&parent) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("parent command '{parent}' does not exist"),
            ));
        }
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
    let insertion = format!(
        "        // zora:command {path_key}\n{}",
        render_command_chain(path, &escaped_about, 8)
    );
    source.insert_str(insertion_at, &insertion);
    fs::write(&main_path, source)?;
    Ok(main_path)
}

fn command_index(source: &str) -> io::Result<HashSet<String>> {
    let file = syn::parse_file(source).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("could not parse src/main.rs: {error}"),
        )
    })?;
    let mut collector = CommandCollector::default();
    collector.visit_file(&file);

    for line in source.lines() {
        if let Some(path) = line.trim().strip_prefix("// zora:command ") {
            collector.names.insert(path.trim().to_owned());
        }
    }
    Ok(collector.names)
}

#[derive(Default)]
struct CommandCollector {
    names: HashSet<String>,
}

impl<'ast> Visit<'ast> for CommandCollector {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let syn::Expr::Path(path) = &*call.func {
            let segments: Vec<String> = path
                .path
                .segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect();
            if segments.len() >= 2
                && segments[segments.len() - 2] == "Command"
                && segments[segments.len() - 1] == "new"
                && let Some(syn::Expr::Lit(literal)) = call.args.first()
                && let syn::Lit::Str(value) = &literal.lit
            {
                self.names.insert(value.value());
            }
        }
        syn::visit::visit_expr_call(self, call);
    }

    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        let is_subcommand = item.attrs.iter().any(|attribute| {
            attribute.path().is_ident("derive")
                && attribute
                    .parse_args_with(
                        syn::punctuated::Punctuated::<syn::Path, syn::Token![,]>::parse_terminated,
                    )
                    .is_ok_and(|paths| {
                        paths.iter().any(|path| {
                            path.segments
                                .last()
                                .is_some_and(|segment| segment.ident == "ZoraSubcommand")
                        })
                    })
        });
        if is_subcommand {
            for variant in &item.variants {
                let mut name = kebab_case(&variant.ident.to_string());
                for attribute in &variant.attrs {
                    if !attribute.path().is_ident("zora") {
                        continue;
                    }
                    let _ = attribute.parse_nested_meta(|meta| {
                        if meta.path.is_ident("name") {
                            let value = meta.value()?.parse::<syn::LitStr>()?;
                            name = value.value();
                        } else if meta.input.peek(syn::Token![=]) {
                            let _: syn::Expr = meta.value()?.parse()?;
                        }
                        Ok(())
                    });
                }
                self.names.insert(name);
            }
        }
        syn::visit::visit_item_enum(self, item);
    }
}

fn kebab_case(ident: &str) -> String {
    let mut output = String::new();
    let mut previous_was_lower_or_digit = false;

    for (index, character) in ident.chars().enumerate() {
        if character == '_' {
            output.push('-');
            previous_was_lower_or_digit = false;
            continue;
        }

        if character.is_uppercase() {
            if index > 0 && previous_was_lower_or_digit {
                output.push('-');
            }
            output.extend(character.to_lowercase());
            previous_was_lower_or_digit = false;
        } else {
            output.push(character);
            previous_was_lower_or_digit = character.is_lowercase() || character.is_ascii_digit();
        }
    }

    output
}

fn render_command_chain(path: &[String], escaped_about: &str, indent: usize) -> String {
    let spaces = " ".repeat(indent);
    let leaf = path.last().expect("command path is not empty");
    let escaped_leaf = rust_string_escape(leaf);

    if path.len() == 1 {
        return format!(
            "{spaces}.subcommand(\n{body}zora::Command::new(\"{escaped_leaf}\")\n{method}.about(\"{escaped_about}\")\n{method}.action(|_ctx| {{\n{action}println!(\"{escaped_leaf}\");\n{action}Ok(())\n{method}}}),\n{spaces})\n",
            body = " ".repeat(indent + 4),
            method = " ".repeat(indent + 8),
            action = " ".repeat(indent + 12),
        );
    }

    let parent = rust_string_escape(&path[0]);
    let child = render_command_chain(&path[1..], escaped_about, indent + 8);
    format!(
        "{spaces}.configure_subcommand(\"{parent}\", |command| {{\n{command}command\n{child}{spaces}}})\n",
        command = " ".repeat(indent + 4),
    )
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
        let contents = match license.to_ascii_lowercase().as_str() {
            "mit" => Some(license_text(MIT_LICENSE, name, metadata)),
            "apache-2.0" => Some(APACHE_LICENSE.to_owned()),
            "bsd-2-clause" => Some(license_text(BSD_2_CLAUSE_LICENSE, name, metadata)),
            "bsd-3-clause" => Some(license_text(BSD_3_CLAUSE_LICENSE, name, metadata)),
            "isc" => Some(license_text(ISC_LICENSE, name, metadata)),
            "zlib" => Some(license_text(ZLIB_LICENSE, name, metadata)),
            "unlicense" => Some(UNLICENSE.to_owned()),
            _ => None,
        };
        if let Some(contents) = contents {
            files.push(ProjectFile {
                path: PathBuf::from("LICENSE"),
                contents,
            });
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

fn license_text(template: &str, name: &str, metadata: &ProjectMetadata) -> String {
    let holder = metadata.author.as_deref().unwrap_or(name);
    template
        .replace(
            "__YEAR__",
            &utc_year_from_days(current_utc_days()).to_string(),
        )
        .replace("__HOLDER__", holder)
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
