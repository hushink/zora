use zora::{Command, Flag, Invocation, Parsed, ValueParser};

fn runnable(name: &str) -> Command {
    Command::new(name).action(|_| Ok(()))
}

fn expect_run(parsed: Parsed) -> Invocation {
    match parsed {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

fn string_flag(name: &str) -> Flag {
    Flag::new(name, ValueParser::string())
}

fn u32_flag(name: &str) -> Flag {
    Flag::new(name, ValueParser::u32())
}

#[test]
fn parses_long_flag_with_separate_value() {
    let command = runnable("app").flag(string_flag("name"));

    let invocation = expect_run(command.try_parse_from(["app", "--name", "alice"]).unwrap());

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("name")
            .map(String::as_str),
        Some("alice")
    );
}

#[test]
fn parses_long_flag_with_equals_value() {
    let command = runnable("app").flag(string_flag("name"));

    let invocation = expect_run(command.try_parse_from(["app", "--name=alice"]).unwrap());

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("name")
            .map(String::as_str),
        Some("alice")
    );
}

#[test]
fn parses_short_flag_with_separate_value() {
    let command = runnable("app").flag(string_flag("name").short('n'));

    let invocation = expect_run(command.try_parse_from(["app", "-n", "alice"]).unwrap());

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("name")
            .map(String::as_str),
        Some("alice")
    );
}

#[test]
fn parses_short_flag_with_attached_value() {
    let command = runnable("app").flag(string_flag("name").short('n'));

    let invocation = expect_run(command.try_parse_from(["app", "-nalice"]).unwrap());

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("name")
            .map(String::as_str),
        Some("alice")
    );
}

#[test]
fn parses_short_flag_with_equals_value() {
    let command = runnable("app").flag(string_flag("name").short('n'));

    let invocation = expect_run(command.try_parse_from(["app", "-n=alice"]).unwrap());

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("name")
            .map(String::as_str),
        Some("alice")
    );
}

#[test]
fn parses_typed_numeric_value() {
    let command = runnable("app").flag(u32_flag("count"));

    let invocation = expect_run(command.try_parse_from(["app", "--count", "3"]).unwrap());

    assert_eq!(
        invocation.matches().get_one::<u32>("count").copied(),
        Some(3)
    );
}

#[test]
fn invalid_numeric_value_is_reported() {
    let command = runnable("app").flag(u32_flag("count"));

    let error = command
        .try_parse_from(["app", "--count", "abc"])
        .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("invalid value 'abc' for '--count'"),
        "{error}"
    );
}

#[test]
fn missing_value_is_reported() {
    let command = runnable("app").flag(string_flag("name"));

    let error = command.try_parse_from(["app", "--name"]).unwrap_err();

    assert!(error.to_string().contains("requires a value"), "{error}");
}

#[test]
fn value_flag_consumes_next_token_even_if_it_starts_with_a_dash() {
    let command = runnable("app").flag(string_flag("name"));

    let invocation = expect_run(command.try_parse_from(["app", "--name", "-x"]).unwrap());

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("name")
            .map(String::as_str),
        Some("-x")
    );
}

#[test]
fn boolean_flag_does_not_consume_next_token() {
    let command = runnable("app")
        .flag(Flag::new("verbose", ValueParser::bool()))
        .positional(zora::Positional::new("value"));

    let invocation = expect_run(
        command
            .try_parse_from(["app", "--verbose", "hello"])
            .unwrap(),
    );

    assert!(invocation.matches().get_flag("verbose"));
    assert_eq!(
        invocation.matches().get_positional("value"),
        Some(std::ffi::OsStr::new("hello"))
    );
}

#[test]
fn combined_short_flags_with_trailing_value_flag() {
    let command = runnable("app")
        .flag(Flag::new("verbose", ValueParser::bool()).short('v'))
        .flag(u32_flag("count").short('c'));

    let invocation = expect_run(command.try_parse_from(["app", "-vc3"]).unwrap());

    assert!(invocation.matches().get_flag("verbose"));
    assert_eq!(
        invocation.matches().get_one::<u32>("count").copied(),
        Some(3)
    );
}

#[test]
fn absent_value_flag_returns_none() {
    let command = runnable("app").flag(string_flag("name"));

    let invocation = expect_run(command.try_parse_from(["app"]).unwrap());

    assert!(invocation.matches().get_one::<String>("name").is_none());
}
