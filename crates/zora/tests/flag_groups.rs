use zora::{Command, Flag, ValueParser};

fn bool_flag(name: &str) -> Flag {
    Flag::new(name, ValueParser::bool())
}

fn runnable(name: &str) -> Command {
    Command::new(name).action(|_| Ok(()))
}

#[test]
fn required_together_requires_all_flags_when_one_is_used() {
    let command = runnable("app")
        .flag(bool_flag("user"))
        .flag(bool_flag("password"))
        .required_together(["user", "password"]);

    command
        .try_parse_from(["app", "--user", "--password"])
        .unwrap();
    command.try_parse_from(["app"]).unwrap();

    let error = command.try_parse_from(["app", "--user"]).unwrap_err();
    assert!(
        error.to_string().contains("must be used together"),
        "{error}"
    );
}

#[test]
fn one_required_requires_one_flag() {
    let command = runnable("app")
        .flag(bool_flag("user"))
        .flag(bool_flag("token"))
        .one_required(["user", "token"]);

    command.try_parse_from(["app", "--user"]).unwrap();

    let error = command.try_parse_from(["app"]).unwrap_err();
    assert!(error.to_string().contains("is required"), "{error}");
}

#[test]
fn mutually_exclusive_rejects_combinations() {
    let command = runnable("app")
        .flag(bool_flag("json"))
        .flag(bool_flag("yaml"))
        .mutually_exclusive(["json", "yaml"]);

    command.try_parse_from(["app", "--json"]).unwrap();

    let error = command
        .try_parse_from(["app", "--json", "--yaml"])
        .unwrap_err();
    assert!(
        error.to_string().contains("cannot be used together"),
        "{error}"
    );
}

#[test]
fn default_values_do_not_satisfy_flag_constraints() {
    let command = runnable("app")
        .flag(bool_flag("user").default_value("true"))
        .flag(bool_flag("token"))
        .one_required(["user", "token"]);

    let error = command.try_parse_from(["app"]).unwrap_err();
    assert!(error.to_string().contains("is required"), "{error}");
}
