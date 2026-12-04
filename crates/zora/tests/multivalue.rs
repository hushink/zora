use zora::{Command, Flag, Invocation, Parsed, Positional, ValueParser, args};

fn runnable(name: &str) -> Command {
    Command::new(name).action(|_| Ok(()))
}

fn expect_run(parsed: Parsed) -> Invocation {
    match parsed {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn multi_flag_collects_repeated_values() {
    let command = runnable("app").flag(Flag::new("tag", ValueParser::string()).multiple());

    let invocation = expect_run(
        command
            .try_parse_from(["app", "--tag", "a", "--tag", "b"])
            .unwrap(),
    );

    let values: Vec<&str> = invocation
        .matches()
        .get_many::<String>("tag")
        .map(String::as_str)
        .collect();
    assert_eq!(values, ["a", "b"]);
}

#[test]
fn scalar_flag_keeps_last_value() {
    let command = runnable("app").flag(Flag::new("name", ValueParser::string()));

    let invocation = expect_run(
        command
            .try_parse_from(["app", "--name", "a", "--name", "b"])
            .unwrap(),
    );

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("name")
            .map(String::as_str),
        Some("b")
    );
}

#[test]
fn delimiter_splits_values() {
    let command = runnable("app").flag(
        Flag::new("tag", ValueParser::string())
            .multiple()
            .value_delimiter(','),
    );

    let invocation = expect_run(command.try_parse_from(["app", "--tag", "a,b"]).unwrap());

    let values: Vec<&str> = invocation
        .matches()
        .get_many::<String>("tag")
        .map(String::as_str)
        .collect();
    assert_eq!(values, ["a", "b"]);
}

#[test]
fn count_flag_counts_occurrences() {
    let command = runnable("app").flag(Flag::new("verbose", ValueParser::count()).short('v'));

    let invocation = expect_run(command.try_parse_from(["app", "-vvv"]).unwrap());
    assert_eq!(invocation.matches().get_count("verbose"), 3);

    let none = expect_run(command.try_parse_from(["app"]).unwrap());
    assert_eq!(none.matches().get_count("verbose"), 0);
}

#[test]
fn flag_possible_values_are_enforced() {
    let command = runnable("app")
        .flag(Flag::new("format", ValueParser::string()).possible_values(["json", "yaml"]));

    command.try_parse_from(["app", "--format", "json"]).unwrap();

    let error = command
        .try_parse_from(["app", "--format", "xml"])
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("invalid value 'xml' for '--format'"),
        "{error}"
    );
}

#[test]
fn flag_possible_values_are_shown_in_help() {
    let command = Command::new("app")
        .flag(Flag::new("format", ValueParser::string()).possible_values(["json", "yaml"]))
        .action(|_| Ok(()));

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(text.contains("[possible values: json, yaml]"), "{text}");
}

#[test]
fn positional_possible_values_are_enforced() {
    let command =
        runnable("app").positional(Positional::new("format").possible_values(["json", "yaml"]));

    command.try_parse_from(["app", "json"]).unwrap();

    let error = command.try_parse_from(["app", "xml"]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("invalid value 'xml' for '<format>'"),
        "{error}"
    );
}

#[test]
fn custom_validator_overrides_positional_possible_values() {
    let command = runnable("app")
        .positional(Positional::new("format").possible_values(["json", "yaml"]))
        .args_validator(args::arbitrary());

    command.try_parse_from(["app", "xml"]).unwrap();
}
