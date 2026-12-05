use zora::{Command, Flag, Parsed, Positional, ValueParser};

fn positional_values(invocation: &zora::Invocation, name: &str) -> Vec<String> {
    invocation
        .matches()
        .get_positional_many(name)
        .iter()
        .map(|value| value.to_string_lossy().into_owned())
        .collect()
}

#[test]
fn positional_accepts_hyphen_values() {
    let command = Command::new("app")
        .positional(Positional::new("args").num_args(0..).allow_hyphen_values())
        .action(|_| Ok(()));

    match command
        .try_parse_from(["app", "--unknown", "-x", "value"])
        .unwrap()
    {
        Parsed::Run(invocation) => {
            assert_eq!(
                positional_values(&invocation, "args"),
                ["--unknown", "-x", "value"]
            );
        }
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn known_flags_still_parse_before_hyphen_values() {
    let command = Command::new("app")
        .flag(Flag::new("verbose", ValueParser::bool()))
        .positional(Positional::new("args").num_args(0..).allow_hyphen_values())
        .action(|_| Ok(()));

    match command
        .try_parse_from(["app", "--verbose", "--other"])
        .unwrap()
    {
        Parsed::Run(invocation) => {
            assert!(invocation.matches().get_flag("verbose"));
            assert_eq!(positional_values(&invocation, "args"), ["--other"]);
        }
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn hyphen_values_are_rejected_without_the_option() {
    let command = Command::new("app")
        .positional(Positional::new("args").num_args(0..))
        .action(|_| Ok(()));

    let error = command.try_parse_from(["app", "--other"]).unwrap_err();

    assert!(error.to_string().contains("unknown flag"), "{error}");
}

#[test]
fn terminator_still_stops_flag_parsing() {
    let command = Command::new("app")
        .flag(Flag::new("verbose", ValueParser::bool()))
        .positional(Positional::new("args").num_args(0..).allow_hyphen_values())
        .action(|_| Ok(()));

    match command.try_parse_from(["app", "--", "--verbose"]).unwrap() {
        Parsed::Run(invocation) => {
            assert!(!invocation.matches().get_flag("verbose"));
            assert_eq!(positional_values(&invocation, "args"), ["--verbose"]);
        }
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn hyphen_values_respect_positional_arity() {
    let command = Command::new("app")
        .positional(Positional::new("first").allow_hyphen_values())
        .action(|_| Ok(()));

    let error = command
        .try_parse_from(["app", "--one", "--two"])
        .unwrap_err();

    assert!(error.to_string().contains("unknown flag"), "{error}");
}
