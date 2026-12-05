use tempfile::tempdir;
use zora::{Command, Flag, Positional, ValueParser};
use zora_doc::{render_yaml, render_yaml_with_inherited, write_yaml_tree, write_yaml_tree_nested};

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
        .flag(
            Flag::new("format", ValueParser::string())
                .help("Output format")
                .possible_values(["json", "yaml"])
                .required(),
        )
        .flag(
            Flag::new("tag", ValueParser::string())
                .multiple()
                .value_delimiter(',')
                .help("Tags"),
        )
        .flag(Flag::new("old", ValueParser::bool()).deprecated("use --verbose"))
        .flag(Flag::new("secret", ValueParser::bool()).hidden())
        .positional(
            Positional::new("file")
                .optional()
                .help("Input file")
                .possible_values(["a.txt", "b.txt"]),
        )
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
fn renders_command_metadata_and_usage() {
    let text = render_yaml(&demo());

    assert!(text.starts_with("name: \"app\"\n"), "{text}");
    assert!(text.contains("synopsis: \"Demo application\""), "{text}");
    assert!(
        text.contains("description: \"A longer description.\""),
        "{text}"
    );
    assert!(text.contains("version: \"1.2.3\""), "{text}");
    assert!(text.contains("usage: \"app "), "{text}");
    assert!(text.contains("aliases:\n  - \"a\""), "{text}");
    assert!(text.contains("example: \"app serve\""), "{text}");
}

#[test]
fn renders_options_and_inherited_options() {
    let global = Flag::new("global", ValueParser::bool()).help("Global flag");
    let text = render_yaml_with_inherited(&demo(), &[&global]);

    assert!(text.contains("options:"), "{text}");
    assert!(
        text.contains("  - name: \"verbose\"\n    shorthand: \"v\"\n    usage: \"Verbose output\""),
        "{text}"
    );
    assert!(
        text.contains("    default_value: \"config.toml\""),
        "{text}"
    );
    assert!(text.contains("    env: \"APP_CONFIG\""), "{text}");
    assert!(text.contains("    required: true"), "{text}");
    assert!(
        text.contains("    possible_values:\n      - \"json\"\n      - \"yaml\""),
        "{text}"
    );
    assert!(text.contains("    multiple: true"), "{text}");
    assert!(text.contains("    value_delimiter: \",\""), "{text}");
    assert!(!text.contains("name: \"old\""), "{text}");
    assert!(!text.contains("name: \"secret\""), "{text}");
    assert!(
        text.contains("inherited_options:\n  - name: \"global\"\n    usage: \"Global flag\""),
        "{text}"
    );
}

#[test]
fn renders_arguments_and_subcommands() {
    let text = render_yaml(&demo());

    assert!(
        text.contains(
            "arguments:\n  - name: \"file\"\n    required: false\n    min_values: 0\n    max_values: 1\n    usage: \"Input file\""
        ),
        "{text}"
    );
    assert!(
        text.contains("    possible_values:\n      - \"a.txt\"\n      - \"b.txt\""),
        "{text}"
    );
    assert!(
        text.contains("  - name: \"rest\"\n    required: false\n    min_values: 0\n    usage: \"Extra values\""),
        "{text}"
    );
    assert!(
        text.contains("subcommands:\n  - name: \"serve\"\n    synopsis: \"Start the server\""),
        "{text}"
    );
    assert!(
        text.contains(
            "  - name: \"legacy\"\n    synopsis: \"Legacy command\"\n    deprecated: true"
        ),
        "{text}"
    );
    assert!(!text.contains("name: \"secret\""), "{text}");
}

#[test]
fn renders_flag_aliases() {
    let command =
        Command::new("app").flag(Flag::new("color", ValueParser::string()).alias("colour"));

    let text = render_yaml(&command);

    assert!(
        text.contains("  - name: \"color\"\n    aliases:\n      - \"colour\""),
        "{text}"
    );
}

#[test]
fn escapes_yaml_strings() {
    let command = Command::new("app").long_about("say \"hi\" \\ bye\nnext\tline");

    let text = render_yaml(&command);

    assert!(
        text.contains("description: \"say \\\"hi\\\" \\\\ bye\\nnext\\tline\""),
        "{text}"
    );
}

#[test]
fn writes_yaml_tree_and_nested_layout() {
    let flat = tempdir().unwrap();
    let files = write_yaml_tree(&demo(), flat.path()).unwrap();

    assert!(flat.path().join("app.yaml").exists());
    assert!(flat.path().join("serve.yaml").exists());
    assert!(flat.path().join("start.yaml").exists());
    assert_eq!(files.len(), 4);
    assert!(files.iter().all(|path| {
        path.extension()
            .is_some_and(|extension| extension == "yaml")
    }));

    let nested = tempdir().unwrap();
    write_yaml_tree_nested(&demo(), nested.path()).unwrap();

    assert!(nested.path().join("app.yaml").exists());
    assert!(nested.path().join("serve.yaml").exists());
    assert!(nested.path().join("serve/start.yaml").exists());
}
