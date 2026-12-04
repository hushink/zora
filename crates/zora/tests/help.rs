use zora::{Command, Flag, Parsed, Positional, ValueParser};

#[test]
fn renders_usage_flags_and_positionals() {
    let command = Command::new("app")
        .positional(Positional::new("file"))
        .flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .action(|_| Ok(()));

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();

    assert_eq!(
        String::from_utf8(output).unwrap(),
        "\
Usage:
  app [flags] <file>

Flags:
  -v, --verbose  Verbose output
  -h, --help     Print help
"
    );
}

#[test]
fn renders_commands_alphabetically_and_includes_help() {
    let command = Command::new("app")
        .subcommand(
            Command::new("zeta")
                .about("Zeta command")
                .action(|_| Ok(())),
        )
        .subcommand(
            Command::new("alpha")
                .about("Alpha command")
                .action(|_| Ok(())),
        );

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();

    assert_eq!(
        String::from_utf8(output).unwrap(),
        "\
Usage:
  app [flags] <command>

Available Commands:
  alpha       Alpha command
  completion  Generate shell completion scripts
  help        Print this help message
  zeta        Zeta command

Flags:
  -h, --help  Print help

Use \"app [command] --help\" for more information about a command.
"
    );
}

#[test]
fn renders_global_flags_separately_for_subcommands() {
    let command = Command::new("app")
        .persistent_flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .subcommand(
            Command::new("serve")
                .about("Start the server")
                .flag(Flag::new("port", ValueParser::u32()).help("Port"))
                .action(|_| Ok(())),
        );

    let mut output = Vec::new();
    command
        .render_help_for_path(&["app".to_owned(), "serve".to_owned()], &mut output)
        .unwrap();

    assert_eq!(
        String::from_utf8(output).unwrap(),
        "\
Start the server

Usage:
  app serve [flags]

Flags:
      --port <port>  Port
  -h, --help         Print help

Global Flags:
  -v, --verbose  Verbose output
"
    );
}

#[test]
fn inherited_flags_are_included_in_subcommand_usage() {
    let command = Command::new("app")
        .persistent_flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .subcommand(
            Command::new("serve")
                .disable_help_flag()
                .action(|_| Ok(())),
        );

    let mut output = Vec::new();
    command
        .render_help_for_path(&["app".to_owned(), "serve".to_owned()], &mut output)
        .unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(text.contains("app serve [flags]"), "{text}");
}

#[test]
fn renders_required_and_default_annotations() {
    let command = Command::new("app")
        .flag(
            Flag::new("config", ValueParser::string())
                .required()
                .help("Config file"),
        )
        .flag(
            Flag::new("port", ValueParser::u32())
                .default_value("8080")
                .help("Port"),
        )
        .action(|_| Ok(()));

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(text.contains("Config file (required)"), "{text}");
    assert!(text.contains("Port [default: 8080]"), "{text}");
}

#[test]
fn help_flag_requests_help() {
    let command = Command::new("app").action(|_| Ok(()));

    match command.try_parse_from(["app", "--help"]).unwrap() {
        Parsed::Help { path } => assert_eq!(path, ["app"]),
        other => panic!("expected help, got {other:?}"),
    }
}

#[test]
fn short_help_flag_requests_help() {
    let command = Command::new("app").action(|_| Ok(()));

    match command.try_parse_from(["app", "-h"]).unwrap() {
        Parsed::Help { path } => assert_eq!(path, ["app"]),
        other => panic!("expected help, got {other:?}"),
    }
}

#[test]
fn help_subcommand_requests_help_for_target() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    match command.try_parse_from(["app", "help", "serve"]).unwrap() {
        Parsed::Help { path } => assert_eq!(path, ["app", "serve"]),
        other => panic!("expected help, got {other:?}"),
    }
}

#[test]
fn help_subcommand_without_target_requests_root_help() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    match command.try_parse_from(["app", "help"]).unwrap() {
        Parsed::Help { path } => assert_eq!(path, ["app"]),
        other => panic!("expected help, got {other:?}"),
    }
}
