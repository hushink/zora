use std::io::{self, Write};

use zora::{Command, DefaultHelpRenderer, Flag, HelpRenderer, Parsed, Positional, ValueParser};

fn runnable(name: &str) -> Command {
    Command::new(name).action(|_| Ok(()))
}

fn expect_run(parsed: Parsed) -> zora::Invocation {
    match parsed {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn exposes_command_introspection() {
    let command = Command::new("app")
        .flag(Flag::new("verbose", ValueParser::bool()))
        .persistent_flag(Flag::new("config", ValueParser::string()))
        .positional(Positional::new("file"))
        .subcommand(Command::new("serve").alias("s").action(|_| Ok(())));

    assert_eq!(command.name(), "app");
    assert_eq!(command.subcommands().len(), 1);
    assert_eq!(command.subcommands()[0].name(), "serve");

    let flag_names: Vec<&str> = command.flags().map(Flag::name).collect();
    assert_eq!(flag_names, ["verbose", "config"]);

    assert_eq!(command.positionals().len(), 1);
    assert_eq!(command.positionals()[0].name(), "file");

    assert_eq!(
        command.find_subcommand("s").map(Command::name),
        Some("serve")
    );

    let path = command
        .command_path(&["app".to_owned(), "serve".to_owned()])
        .unwrap();
    assert_eq!(path.len(), 2);
}

#[test]
fn supports_mutable_registration() {
    let mut command = Command::new("app").action(|_| Ok(()));
    command
        .add_flag(Flag::new("verbose", ValueParser::bool()))
        .add_positional(Positional::new("file").optional())
        .add_subcommand(Command::new("serve").action(|_| Ok(())));

    command.validate().unwrap();
    command
        .try_parse_from(["app", "--verbose", "input"])
        .unwrap();
}

#[test]
fn configures_subcommand_by_name() {
    let command = Command::new("app")
        .subcommand(Command::new("serve"))
        .configure_subcommand("serve", |command| command.action(|_| Ok(())));

    command.validate().unwrap();
}

#[test]
fn renders_usage_to_a_writer() {
    let command = Command::new("app")
        .flag(Flag::new("verbose", ValueParser::bool()))
        .positional(Positional::new("file"));

    let mut output = Vec::new();
    command.render_usage_to(&mut output).unwrap();

    assert_eq!(
        String::from_utf8(output).unwrap(),
        "Usage:\n  app [flags] <file>\n"
    );
}

#[test]
fn supports_custom_help_renderers() {
    struct Custom;

    impl HelpRenderer for Custom {
        fn render(
            &self,
            command: &Command,
            usage_prefix: &str,
            _inherited: &[&Flag],
            writer: &mut dyn Write,
        ) -> io::Result<()> {
            writeln!(writer, "CUSTOM {usage_prefix} {}", command.name())
        }
    }

    let command = Command::new("app").action(|_| Ok(()));

    let mut output = Vec::new();
    command.render_help_with(&Custom, &mut output).unwrap();

    assert_eq!(String::from_utf8(output).unwrap(), "CUSTOM app app\n");
}

#[test]
fn custom_help_renderers_support_subcommand_paths() {
    struct Custom;

    impl HelpRenderer for Custom {
        fn render(
            &self,
            command: &Command,
            usage_prefix: &str,
            _inherited: &[&Flag],
            writer: &mut dyn Write,
        ) -> io::Result<()> {
            writeln!(writer, "CUSTOM {usage_prefix} {}", command.name())
        }
    }

    let command = Command::new("app").subcommand(
        Command::new("serve")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    let mut output = Vec::new();
    command
        .render_help_for_path_with(
            &["app".to_owned(), "serve".to_owned()],
            &Custom,
            &mut output,
        )
        .unwrap();

    assert_eq!(
        String::from_utf8(output).unwrap(),
        "CUSTOM app serve serve\n"
    );
}

#[test]
fn default_help_renderer_matches_help_output() {
    let command = Command::new("app").action(|_| Ok(()));

    let mut expected = Vec::new();
    command.render_help_to(&mut expected).unwrap();

    let mut actual = Vec::new();
    command
        .render_help_with(&DefaultHelpRenderer, &mut actual)
        .unwrap();

    assert_eq!(actual, expected);
}

#[test]
fn try_get_many_returns_all_values() {
    let command = runnable("app").flag(Flag::new("tag", ValueParser::string()).multiple());
    let invocation = expect_run(
        command
            .try_parse_from(["app", "--tag", "a", "--tag", "b"])
            .unwrap(),
    );

    let values: Vec<&str> = invocation
        .matches()
        .try_get_many::<String>("tag")
        .unwrap()
        .map(String::as_str)
        .collect();
    assert_eq!(values, ["a", "b"]);

    let error = match invocation.matches().try_get_many::<u32>("tag") {
        Ok(_) => panic!("expected a type mismatch"),
        Err(error) => error,
    };
    assert!(error.to_string().contains("different type"), "{error}");
}

#[test]
fn num_args_accepts_inclusive_ranges() {
    let command = runnable("app").positional(Positional::new("files").num_args(0..=2));

    command.try_parse_from(["app"]).unwrap();
    command.try_parse_from(["app", "a", "b"]).unwrap();

    let error = command.try_parse_from(["app", "a", "b", "c"]).unwrap_err();
    assert!(
        error.to_string().contains("unexpected argument 'c'"),
        "{error}"
    );
}

#[test]
fn num_args_accepts_exact_counts() {
    let command = runnable("app").positional(Positional::new("files").num_args(2));

    command.try_parse_from(["app", "a", "b"]).unwrap();

    let error = command.try_parse_from(["app", "a"]).unwrap_err();
    assert!(error.to_string().contains("required argument"), "{error}");
}
