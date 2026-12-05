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
fn flag_constraints_accept_aliases() {
    let command = runnable("app")
        .flag(bool_flag("user").alias("username"))
        .flag(bool_flag("password").alias("pass"))
        .required_together(["username", "pass"]);

    command
        .try_parse_from(["app", "--username", "--pass"])
        .unwrap();

    let error = command.try_parse_from(["app", "--username"]).unwrap_err();
    assert!(
        error.to_string().contains("must be used together"),
        "{error}"
    );
}

#[test]
fn aliases_satisfy_one_required_and_mutually_exclusive_groups() {
    let command = runnable("app")
        .flag(bool_flag("user").alias("username"))
        .flag(bool_flag("token").alias("api-token"))
        .one_required(["username", "api-token"])
        .mutually_exclusive(["username", "api-token"]);

    command.try_parse_from(["app", "--username"]).unwrap();
    command.try_parse_from(["app", "--api-token"]).unwrap();

    let missing = command.try_parse_from(["app"]).unwrap_err();
    assert!(missing.to_string().contains("is required"), "{missing}");

    let both = command
        .try_parse_from(["app", "--username", "--api-token"])
        .unwrap_err();
    assert!(
        both.to_string().contains("cannot be used together"),
        "{both}"
    );
}

#[test]
fn constraint_validation_rejects_canonical_alias_duplicates() {
    let command = runnable("app")
        .flag(bool_flag("user").alias("username"))
        .required_together(["user", "username"]);

    let error = command.validate().unwrap_err();

    assert!(
        error.to_string().contains("repeats '--username'"),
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
