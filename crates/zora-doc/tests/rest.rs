use tempfile::tempdir;
use zora::{Command, Flag, Positional, ValueParser};
use zora_doc::{render_rest, render_rest_with_inherited, write_rest_tree, write_rest_tree_nested};

fn demo() -> Command {
    Command::new("app")
        .about("Demo application")
        .long_about("A longer description.")
        .version("1.2.3")
        .alias("a")
        .example("app serve")
        .flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .flag(
            Flag::new("config", ValueParser::string())
                .help("Config file")
                .default_value("config.toml")
                .env("APP_CONFIG"),
        )
        .flag(Flag::new("old", ValueParser::bool()).deprecated("use --verbose"))
        .flag(Flag::new("secret", ValueParser::bool()).hidden())
        .positional(Positional::new("file").optional().help("Input file"))
        .positional(Positional::new("rest").num_args(0..).help("Extra values"))
        .subcommand(
            Command::new("serve")
                .about("Start the server")
                .subcommand(Command::new("start").about("Start it").action(|_| Ok(())))
                .action(|_| Ok(())),
        )
        .subcommand(
            Command::new("secret")
                .about("Hidden command")
                .hidden()
                .action(|_| Ok(())),
        )
        .subcommand(
            Command::new("legacy")
                .about("Legacy command")
                .deprecated("use serve")
                .action(|_| Ok(())),
        )
        .action(|_| Ok(()))
}

#[test]
fn renders_title_synopsis_usage_and_metadata() {
    let text = render_rest(&demo());

    assert!(text.starts_with("app\n===\n"), "{text}");
    assert!(text.contains("Demo application"), "{text}");
    assert!(text.contains("A longer description."), "{text}");
    assert!(text.contains("Version: 1.2.3"), "{text}");
    assert!(text.contains("Aliases: a"), "{text}");
    assert!(text.contains("Synopsis\n--------\n"), "{text}");
    assert!(text.contains(".. code-block:: text"), "{text}");
    assert!(
        text.contains("   app [flags] [file] [rest]... <command>"),
        "{text}"
    );
    assert!(text.contains("Examples\n--------\n"), "{text}");
    assert!(text.contains("   app serve"), "{text}");
}

#[test]
fn renders_commands_arguments_and_options() {
    let text = render_rest(&demo());

    assert!(
        text.contains("Commands\n--------\n\n* ``serve`` — Start the server"),
        "{text}"
    );
    assert!(
        text.contains("* ``legacy`` — Legacy command (deprecated)"),
        "{text}"
    );
    assert!(!text.contains("Hidden command"), "{text}");
    assert!(
        text.contains("Arguments\n---------\n\n``file``\n    Input file"),
        "{text}"
    );
    assert!(
        text.contains("``-v, --verbose``\n    Verbose output"),
        "{text}"
    );
    assert!(
        text.contains(
            "``--config <config>``\n    Config file [default: config.toml] [env: APP_CONFIG]"
        ),
        "{text}"
    );
    assert!(!text.contains("--old"), "{text}");
    assert!(!text.contains("--secret"), "{text}");
}

#[test]
fn renders_inherited_options() {
    let global = Flag::new("global", ValueParser::bool()).help("Global flag");
    let text = render_rest_with_inherited(&demo(), &[&global]);

    assert!(
        text.contains("Global Options\n--------------\n\n``--global``\n    Global flag"),
        "{text}"
    );
}

#[test]
fn writes_rest_tree_and_nested_layout() {
    let flat = tempdir().unwrap();
    let files = write_rest_tree(&demo(), flat.path()).unwrap();

    assert!(flat.path().join("app.rst").exists());
    assert!(flat.path().join("serve.rst").exists());
    assert!(flat.path().join("start.rst").exists());
    assert_eq!(files.len(), 4);
    assert!(
        files
            .iter()
            .all(|path| path.extension().is_some_and(|extension| extension == "rst"))
    );

    let nested = tempdir().unwrap();
    write_rest_tree_nested(&demo(), nested.path()).unwrap();

    assert!(nested.path().join("app.rst").exists());
    assert!(nested.path().join("serve.rst").exists());
    assert!(nested.path().join("serve/start.rst").exists());
}
