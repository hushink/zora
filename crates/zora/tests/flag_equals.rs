use std::ffi::OsString;

use zora::{Command, Flag, Parsed, ValueParser};

fn parse_port(command: &Command, args: &[&str]) -> Result<Option<u16>, zora::Error> {
    match command.try_parse_from(args.iter().copied())? {
        Parsed::Run(invocation) => Ok(invocation.matches().get_one::<u16>("port").copied()),
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn require_equals_accepts_inline_values() {
    let command = Command::new("app")
        .flag(Flag::new("port", ValueParser::u16()).require_equals())
        .action(|_| Ok(()));

    assert_eq!(
        parse_port(&command, &["app", "--port=8080"]).unwrap(),
        Some(8080)
    );
}

#[test]
fn require_equals_rejects_separate_values() {
    let command = Command::new("app")
        .flag(Flag::new("port", ValueParser::u16()).require_equals())
        .action(|_| Ok(()));

    let error = command
        .try_parse_from(["app", "--port", "8080"])
        .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("requires a value in the form '--port=<value>'"),
        "{error}"
    );
}

#[test]
fn require_equals_applies_to_short_flags() {
    let command = Command::new("app")
        .flag(
            Flag::new("port", ValueParser::u16())
                .short('p')
                .require_equals(),
        )
        .action(|_| Ok(()));

    assert_eq!(
        parse_port(&command, &["app", "-p=8080"]).unwrap(),
        Some(8080)
    );

    let attached = command.try_parse_from(["app", "-p8080"]).unwrap_err();
    assert!(
        attached
            .to_string()
            .contains("requires a value in the form '-p=<value>'"),
        "{attached}"
    );

    let missing = command.try_parse_from(["app", "-p"]).unwrap_err();
    assert!(
        missing
            .to_string()
            .contains("requires a value in the form '-p=<value>'"),
        "{missing}"
    );
}

#[test]
fn require_equals_short_flags_use_default_missing_values() {
    let command = Command::new("app")
        .flag(
            Flag::new("color", ValueParser::string())
                .short('c')
                .require_equals()
                .default_missing_value("auto")
                .possible_values(["auto", "never"]),
        )
        .action(|_| Ok(()));

    match command.try_parse_from(["app", "-c"]).unwrap() {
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
fn require_equals_short_flags_are_not_pending_in_completion() {
    let command = Command::new("app")
        .flag(
            Flag::new("port", ValueParser::u16())
                .short('p')
                .require_equals()
                .possible_values(["80", "81"]),
        )
        .action(|_| Ok(()));

    let result = command.complete_from(["-p", ""].map(OsString::from));

    assert!(result.candidates().is_empty(), "{:?}", result.candidates());
}

#[test]
fn require_equals_uses_default_missing_values() {
    let command = Command::new("app")
        .flag(
            Flag::new("color", ValueParser::string())
                .require_equals()
                .default_missing_value("auto")
                .possible_values(["auto", "never"]),
        )
        .action(|_| Ok(()));

    match command.try_parse_from(["app", "--color"]).unwrap() {
        Parsed::Run(invocation) => {
            assert_eq!(
                invocation.matches().get_one::<String>("color"),
                Some(&"auto".to_owned())
            );
        }
        other => panic!("expected a runnable invocation, got {other:?}"),
    }

    match command.try_parse_from(["app", "--color=never"]).unwrap() {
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
fn require_equals_requires_a_value_flag() {
    let command = Command::new("app")
        .flag(Flag::new("verbose", ValueParser::bool()).require_equals())
        .action(|_| Ok(()));

    let error = command.validate().unwrap_err();

    assert!(error.to_string().contains("require_equals"), "{error}");
}

#[test]
fn require_equals_does_not_complete_separate_values() {
    let command = Command::new("app")
        .flag(
            Flag::new("port", ValueParser::u16())
                .require_equals()
                .possible_values(["80", "81"]),
        )
        .action(|_| Ok(()));

    let result = command.complete_from(["--port", ""].map(OsString::from));

    assert!(result.candidates().is_empty(), "{:?}", result.candidates());
}

#[test]
fn help_shows_equals_value_syntax() {
    let command = Command::new("app")
        .flag(Flag::new("port", ValueParser::u16()).require_equals())
        .action(|_| Ok(()));

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let help = String::from_utf8(output).unwrap();

    assert!(help.contains("--port=<port>"), "{help}");
}
