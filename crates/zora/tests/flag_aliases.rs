use std::ffi::OsString;

use zora::{Command, Flag, Parsed, ValueParser};

fn command() -> Command {
    Command::new("app")
        .flag(
            Flag::new("color", ValueParser::string())
                .alias("colour")
                .help("Color mode")
                .possible_values(["auto", "never"]),
        )
        .action(|_| Ok(()))
}

fn complete(command: &Command, tokens: &[&str]) -> Vec<String> {
    command
        .complete_from(tokens.iter().map(OsString::from))
        .candidates()
        .iter()
        .map(|candidate| candidate.value().to_owned())
        .collect()
}

fn help(command: &Command) -> String {
    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    String::from_utf8(output).unwrap()
}

#[test]
fn parses_long_flag_alias() {
    let command = command();

    match command
        .try_parse_from(["app", "--colour", "never"])
        .unwrap()
    {
        Parsed::Run(invocation) => {
            assert_eq!(
                invocation.matches().get_one::<String>("color"),
                Some(&"never".to_owned())
            );
        }
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn parses_long_flag_alias_with_inline_value() {
    let command = command();

    match command.try_parse_from(["app", "--colour=auto"]).unwrap() {
        Parsed::Run(invocation) => {
            assert_eq!(
                invocation.matches().get_one::<String>("color"),
                Some(&"auto".to_owned())
            );
        }
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn completes_long_flag_aliases() {
    let values = complete(&command(), &["app", "--col"]);

    assert!(values.contains(&"--color".to_owned()), "{values:?}");
    assert!(values.contains(&"--colour".to_owned()), "{values:?}");
}

#[test]
fn shows_flag_aliases_in_help() {
    let text = help(&command());

    assert!(text.contains("[aliases: colour]"), "{text}");
}

#[test]
fn rejects_flag_aliases_that_conflict_with_names() {
    let command = Command::new("app")
        .flag(Flag::new("color", ValueParser::string()).alias("verbose"))
        .flag(Flag::new("verbose", ValueParser::bool()))
        .action(|_| Ok(()));

    let error = command.validate().unwrap_err();

    assert!(
        error.to_string().contains("duplicate flag '--verbose'"),
        "{error}"
    );
}

#[test]
fn rejects_duplicate_flag_aliases() {
    let command = Command::new("app")
        .flag(Flag::new("color", ValueParser::string()).alias("colour"))
        .flag(Flag::new("output", ValueParser::string()).alias("colour"))
        .action(|_| Ok(()));

    let error = command.validate().unwrap_err();

    assert!(
        error.to_string().contains("duplicate flag '--colour'"),
        "{error}"
    );
}

#[test]
fn rejects_invalid_flag_aliases() {
    for alias in ["", "bad alias", "bad=alias"] {
        let command = Command::new("app")
            .flag(Flag::new("color", ValueParser::string()).alias(alias))
            .action(|_| Ok(()));

        let error = command.validate().unwrap_err();

        assert!(
            error.to_string().contains("flag alias"),
            "{alias:?}: {error}"
        );
    }
}
