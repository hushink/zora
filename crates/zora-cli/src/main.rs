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

                    let parent = ctx
                        .matches
                        .get_one::<PathBuf>("path")
                        .map(PathBuf::as_path)
                        .unwrap_or_else(|| Path::new("."));

                    match zora_cli::create_project(&name.to_string_lossy(), parent, &options) {
                        Ok(path) => {
                            println!("Created project at {}", path.display());
                            Ok(())
                        }
                        Err(error) => Err(zora::RuntimeError::new(error).into()),
                    }
                }),
        )
        .run()
}
