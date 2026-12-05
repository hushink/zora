use zora::{Command, Flag, Parsed, ValueParser};

fn output_flags() -> Command {
    Command::new("app")
        .flag(Flag::new("json", ValueParser::bool()).overrides_with("yaml"))
        .flag(Flag::new("yaml", ValueParser::bool()))
        .action(|_| Ok(()))
}

fn invocation(command: &Command, args: &[&str]) -> zora::Invocation {
    match command.try_parse_from(args.iter().copied()).unwrap() {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn last_flag_wins() {
    let command = output_flags();

    let json_first = invocation(&command, &["app", "--json", "--yaml"]);
    let json_first = json_first.matches();
    assert!(!json_first.get_flag("json"));
    assert!(json_first.get_flag("yaml"));

    let yaml_first = invocation(&command, &["app", "--yaml", "--json"]);
    let yaml_first = yaml_first.matches();
    assert!(yaml_first.get_flag("json"));
    assert!(!yaml_first.get_flag("yaml"));
}

#[test]
fn aliases_participate_in_overrides() {
    let command = Command::new("app")
        .flag(
            Flag::new("json", ValueParser::bool())
                .alias("json-out")
                .overrides_with("yaml"),
        )
        .flag(Flag::new("yaml", ValueParser::bool()))
        .action(|_| Ok(()));

    let result = invocation(&command, &["app", "--json-out", "--yaml"]);
    let result = result.matches();

    assert!(!result.get_flag("json"));
    assert!(result.get_flag("yaml"));
}

#[test]
fn overrides_are_transitive_within_a_group() {
    let command = Command::new("app")
        .flag(Flag::new("a", ValueParser::bool()).overrides_with("b"))
        .flag(Flag::new("b", ValueParser::bool()).overrides_with("c"))
        .flag(Flag::new("c", ValueParser::bool()))
        .action(|_| Ok(()));

    let a_then_c = invocation(&command, &["app", "--a", "--c"]);
    let a_then_c = a_then_c.matches();
    assert!(!a_then_c.get_flag("a"));
    assert!(a_then_c.get_flag("c"));

    let c_then_a = invocation(&command, &["app", "--c", "--a"]);
    let c_then_a = c_then_a.matches();
    assert!(c_then_a.get_flag("a"));
    assert!(!c_then_a.get_flag("c"));
}

#[test]
fn command_line_overrides_defaults_and_environment() {
    let command = Command::new("app")
        .flag(
            Flag::new("json", ValueParser::bool())
                .default_value("true")
                .env("ZORA_TEST_OVERRIDE_JSON")
                .overrides_with("yaml"),
        )
        .flag(Flag::new("yaml", ValueParser::bool()))
        .action(|_| Ok(()));

    let result = invocation(&command, &["app", "--yaml"]);
    let result = result.matches();

    assert!(!result.get_flag("json"));
    assert!(result.get_flag("yaml"));
}

#[test]
fn overriding_flag_satisfies_a_required_target() {
    let command = Command::new("app")
        .flag(Flag::new("yaml", ValueParser::bool()).required())
        .flag(Flag::new("json", ValueParser::bool()).overrides_with("yaml"))
        .action(|_| Ok(()));

    command.try_parse_from(["app", "--json"]).unwrap();
    command.try_parse_from(["app", "--yaml", "--json"]).unwrap();

    let error = command.try_parse_from(["app"]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("required flag '--yaml' was not provided"),
        "{error}"
    );
}

#[test]
fn rejects_unknown_override_targets() {
    let command = Command::new("app")
        .flag(Flag::new("json", ValueParser::bool()).overrides_with("missing"))
        .action(|_| Ok(()));

    let error = command.validate().unwrap_err();

    assert!(
        error
            .to_string()
            .contains("overrides unknown flag '--missing'"),
        "{error}"
    );
}

#[test]
fn rejects_self_overrides() {
    let command = Command::new("app")
        .flag(Flag::new("json", ValueParser::bool()).overrides_with("json"))
        .action(|_| Ok(()));

    let error = command.validate().unwrap_err();

    assert!(
        error.to_string().contains("cannot override itself"),
        "{error}"
    );
}

#[test]
fn rejects_duplicate_override_targets() {
    let command = Command::new("app")
        .flag(
            Flag::new("json", ValueParser::bool())
                .overrides_with("yaml")
                .overrides_with("yaml"),
        )
        .flag(Flag::new("yaml", ValueParser::bool()))
        .action(|_| Ok(()));

    let error = command.validate().unwrap_err();

    assert!(
        error.to_string().contains("repeats override '--yaml'"),
        "{error}"
    );
}

#[test]
fn overrides_accept_aliases_in_declarations() {
    let command = Command::new("app")
        .flag(Flag::new("yaml", ValueParser::bool()).alias("yml"))
        .flag(Flag::new("json", ValueParser::bool()).overrides_with("yml"))
        .action(|_| Ok(()));

    command.validate().unwrap();

    let result = invocation(&command, &["app", "--json", "--yaml"]);
    let result = result.matches();
    assert!(!result.get_flag("json"));
    assert!(result.get_flag("yaml"));
}
