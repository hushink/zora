use zora::{Command, Flag, Invocation, Parsed, ValueParser, ValueSource};

fn runnable(name: &str) -> Command {
    Command::new(name).action(|_| Ok(()))
}

fn expect_run(parsed: Parsed) -> Invocation {
    match parsed {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

fn u32_flag(name: &str) -> Flag {
    Flag::new(name, ValueParser::u32())
}

#[test]
fn missing_required_flag_is_reported() {
    let command = runnable("app").flag(u32_flag("port").required());

    let error = command.try_parse_from(["app"]).unwrap_err();

    assert!(
        error.to_string().contains("required flag '--port'"),
        "{error}"
    );
}

#[test]
fn required_flag_is_accepted_when_provided() {
    let command = runnable("app").flag(u32_flag("port").required());

    let invocation = expect_run(command.try_parse_from(["app", "--port", "8080"]).unwrap());

    assert_eq!(
        invocation.matches().get_one::<u32>("port").copied(),
        Some(8080)
    );
}

#[test]
fn required_flag_on_subcommand_is_enforced() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .flag(u32_flag("port").required())
            .action(|_| Ok(())),
    );

    let error = command.try_parse_from(["app", "serve"]).unwrap_err();

    assert!(
        error.to_string().contains("required flag '--port'"),
        "{error}"
    );
}

#[test]
fn default_value_is_used_when_flag_is_absent() {
    let command = runnable("app").flag(u32_flag("port").default_value("8080"));

    let invocation = expect_run(command.try_parse_from(["app"]).unwrap());

    assert_eq!(
        invocation.matches().get_one::<u32>("port").copied(),
        Some(8080)
    );
}

#[test]
fn default_value_is_overridden_by_command_line() {
    let command = runnable("app").flag(u32_flag("port").default_value("8080"));

    let invocation = expect_run(command.try_parse_from(["app", "--port", "9090"]).unwrap());

    assert_eq!(
        invocation.matches().get_one::<u32>("port").copied(),
        Some(9090)
    );
}

#[test]
fn value_source_reports_default_and_command_line() {
    let command = runnable("app").flag(u32_flag("port").default_value("8080"));

    let defaulted = expect_run(command.try_parse_from(["app"]).unwrap());
    assert_eq!(
        defaulted.matches().value_source("port"),
        Some(ValueSource::Default)
    );

    let provided = expect_run(command.try_parse_from(["app", "--port", "9090"]).unwrap());
    assert_eq!(
        provided.matches().value_source("port"),
        Some(ValueSource::CommandLine)
    );
}

#[test]
fn value_source_is_none_for_absent_optional_flag() {
    let command = runnable("app").flag(u32_flag("port"));

    let invocation = expect_run(command.try_parse_from(["app"]).unwrap());

    assert_eq!(invocation.matches().value_source("port"), None);
}

#[test]
fn invalid_default_value_is_a_build_error() {
    let error = Command::new("app")
        .flag(u32_flag("port").default_value("abc"))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("invalid default value for '--port'"),
        "{error}"
    );
}
