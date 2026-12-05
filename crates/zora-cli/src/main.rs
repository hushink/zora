use std::path::{Path, PathBuf};

use zora::{Command, Flag, Positional, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("zora")
        .about("Scaffold zora command-line applications")
        .version(env!("CARGO_PKG_VERSION"))
        .subcommand(
            Command::new("new")
                .about("Create a new zora project")
                .positional(Positional::new("name"))
                .flag(
                    Flag::new("builder", ValueParser::bool())
                        .help("Generate a builder-style example"),
                )
                .flag(Flag::new("git", ValueParser::bool()).help("Initialize a git repository"))
                .flag(
                    Flag::new("ci", ValueParser::bool())
                        .help("Generate a GitHub Actions CI workflow"),
                )
                .flag(
                    Flag::new("dry-run", ValueParser::bool())
                        .help("Print files without creating the project"),
                )
                .flag(
                    Flag::new("description", ValueParser::string())
                        .value_name("TEXT")
                        .help("Package description and application about text"),
                )
                .flag(
                    Flag::new("author", ValueParser::string())
                        .value_name("NAME")
                        .help("Package author"),
                )
                .flag(
                    Flag::new("license", ValueParser::string())
                        .value_name("SPDX")
                        .help("SPDX license identifier"),
                )
                .flag(
                    Flag::new("path", ValueParser::path())
                        .value_name("DIR")
                        .help("Create the project inside this directory"),
                )
                .action(|ctx| {
                    let Some(name) = ctx.matches.get_positional("name") else {
                        return Err(zora::RuntimeError::new("missing project name").into());
                    };

                    let options = zora_cli::NewOptions {
                        builder: ctx.matches.get_flag("builder"),
                        git: ctx.matches.get_flag("git"),
                    };
                    let metadata = zora_cli::ProjectMetadata {
                        description: ctx.matches.get_one::<String>("description").cloned(),
                        author: ctx.matches.get_one::<String>("author").cloned(),
                        license: ctx.matches.get_one::<String>("license").cloned(),
                    };
                    let templates = zora_cli::ProjectTemplates {
                        ci: ctx.matches.get_flag("ci"),
                    };

                    let parent = ctx
                        .matches
                        .get_one::<PathBuf>("path")
                        .map(PathBuf::as_path)
                        .unwrap_or_else(|| Path::new("."));

                    if ctx.matches.get_flag("dry-run") {
                        return match zora_cli::plan_project_with_templates(
                            &name.to_string_lossy(),
                            parent,
                            &options,
                            &metadata,
                            &templates,
                        ) {
                            Ok(plan) => {
                                println!("Would create project at {}", plan.directory().display());
                                for file in plan.files() {
                                    println!("  {}", file.path().display());
                                }
                                Ok(())
                            }
                            Err(error) => Err(zora::RuntimeError::new(error).into()),
                        };
                    }

                    match zora_cli::create_project_with_templates(
                        &name.to_string_lossy(),
                        parent,
                        &options,
                        &metadata,
                        &templates,
                    ) {
                        Ok(path) => {
                            println!("Created project at {}", path.display());
                            Ok(())
                        }
                        Err(error) => Err(zora::RuntimeError::new(error).into()),
                    }
                }),
        )
        .subcommand(
            Command::new("add")
                .about("Add a command to an existing zora project")
                .positional(Positional::new("name"))
                .flag(
                    Flag::new("about", ValueParser::string())
                        .value_name("TEXT")
                        .help("Command description"),
                )
                .flag(
                    Flag::new("path", ValueParser::path())
                        .value_name("DIR")
                        .help("Project directory (defaults to the current directory)"),
                )
                .action(|ctx| {
                    let Some(name) = ctx.matches.get_positional("name") else {
                        return Err(zora::RuntimeError::new("missing command name").into());
                    };

                    let options = zora_cli::AddOptions {
                        about: ctx.matches.get_one::<String>("about").cloned(),
                    };
                    let directory = ctx
                        .matches
                        .get_one::<PathBuf>("path")
                        .map(PathBuf::as_path)
                        .unwrap_or_else(|| Path::new("."));

                    let name = name.to_string_lossy().into_owned();
                    let path: Vec<String> = name.split(':').map(str::to_owned).collect();
                    let result = if path.len() == 1 {
                        zora_cli::add_command(&path[0], directory, &options)
                    } else {
                        zora_cli::add_command_path(&path, directory, &options)
                    };

                    match result {
                        Ok(path) => {
                            println!("Added command to {}", path.display());
                            Ok(())
                        }
                        Err(error) => Err(zora::RuntimeError::new(error).into()),
                    }
                }),
        )
        .run()
}
