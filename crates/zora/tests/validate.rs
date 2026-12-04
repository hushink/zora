use zora::{Command, Flag, Positional, ValueParser};

fn bool_flag(name: &str) -> Flag {
    Flag::new(name, ValueParser::bool())
}

#[test]
fn accepts_valid_command_tree() {
    Command::new("app")
        .persistent_flag(bool_flag("verbose").short('v'))
        .subcommand(
            Command::new("serve")
                .flag(bool_flag("port"))
                .action(|_| Ok(())),
        )
        .positional(Positional::new("file").optional())
        .validate()
        .unwrap();
}

#[test]
fn rejects_empty_command_name() {
    let err = Command::new("").validate().unwrap_err();
    assert!(
        err.to_string().contains("command name cannot be empty"),
        "{err}"
    );
}

#[test]
fn rejects_duplicate_subcommand_names() {
    let err = Command::new("app")
        .subcommand(Command::new("serve"))
        .subcommand(Command::new("serve"))
        .validate()
        .unwrap_err();
    assert!(
        err.to_string().contains("duplicate subcommand 'serve'"),
        "{err}"
    );
}

#[test]
fn rejects_duplicate_long_flags() {
    let err = Command::new("app")
        .flag(bool_flag("verbose"))
        .flag(bool_flag("verbose"))
        .validate()
        .unwrap_err();
    assert!(
        err.to_string().contains("duplicate flag '--verbose'"),
        "{err}"
    );
}

#[test]
fn rejects_duplicate_shorthands() {
    let err = Command::new("app")
        .flag(bool_flag("verbose").short('v'))
        .flag(bool_flag("version-check").short('v'))
        .validate()
        .unwrap_err();
    assert!(
        err.to_string().contains("duplicate shorthand flag '-v'"),
        "{err}"
    );
}

#[test]
fn rejects_shadowing_inherited_persistent_flag() {
    let err = Command::new("app")
        .persistent_flag(bool_flag("config").short('c'))
        .subcommand(Command::new("serve").flag(bool_flag("config")))
        .validate()
        .unwrap_err();
    assert!(
        err.to_string()
            .contains("flag '--config' conflicts with an inherited persistent flag"),
        "{err}"
    );
}

#[test]
fn rejects_shorthand_conflict_with_inherited_persistent_flag() {
    let err = Command::new("app")
        .persistent_flag(bool_flag("config").short('c'))
        .subcommand(Command::new("serve").flag(bool_flag("color").short('c')))
        .validate()
        .unwrap_err();
    assert!(
        err.to_string()
            .contains("shorthand flag '-c' conflicts with an inherited persistent flag"),
        "{err}"
    );
}

#[test]
fn rejects_optional_positional_before_required() {
    let err = Command::new("app")
        .positional(Positional::new("source").optional())
        .positional(Positional::new("destination").required())
        .validate()
        .unwrap_err();
    assert!(
        err.to_string().contains(
            "optional positional argument 'source' cannot appear before required positional argument 'destination'"
        ),
        "{err}"
    );
}

#[test]
fn rejects_variadic_positional_that_is_not_last() {
    let err = Command::new("app")
        .positional(Positional::new("files").num_args(1..))
        .positional(Positional::new("destination").required())
        .validate()
        .unwrap_err();
    assert!(
        err.to_string()
            .contains("variadic positional argument 'files' must be the last positional argument"),
        "{err}"
    );
}

#[test]
fn rejects_required_flag_with_default_value() {
    let err = Command::new("app")
        .flag(
            Flag::new("config", ValueParser::string())
                .required()
                .default_value("config.toml"),
        )
        .validate()
        .unwrap_err();
    assert!(
        err.to_string()
            .contains("required flag '--config' cannot have a default value"),
        "{err}"
    );
}

#[test]
fn rejects_reserved_subcommand_names() {
    let err = Command::new("app")
        .subcommand(Command::new("__internal"))
        .validate()
        .unwrap_err();
    assert!(
        err.to_string()
            .contains("subcommand name '__internal' is reserved"),
        "{err}"
    );
}
