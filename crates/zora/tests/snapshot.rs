use zora::{Command, Flag, ValueParser};

#[test]
fn help_output_snapshot() {
    let command = Command::new("app")
        .about("Demo application")
        .flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .subcommand(
            Command::new("serve")
                .about("Start the server")
                .action(|_| Ok(())),
        );

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    insta::assert_snapshot!(text, @r#"
    Demo application

    Usage:
      app [flags] <command>

    Available Commands:
      completion  Generate shell completion scripts
      help        Print this help message
      serve       Start the server

    Flags:
      -v, --verbose  Verbose output
      -h, --help     Print help

    Use "app [command] --help" for more information about a command.
    "#);
}
