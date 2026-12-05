use zora::{Command, Flag, Group, Positional, ValueParser};

fn bool_flag(name: &str) -> Flag {
    Flag::new(name, ValueParser::bool())
}

#[test]
fn rejects_non_runnable_leaf_command() {
    let err = Command::new("app")
        .subcommand(Command::new("serve"))
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("not runnable"), "{err}");
}

#[test]
fn accepts_non_runnable_parent_with_subcommands() {
    Command::new("app")
        .subcommand(Command::new("serve").action(|_| Ok(())))
        .validate()
        .unwrap();
}

#[test]
fn rejects_duplicate_aliases() {
    let err = Command::new("app")
        .subcommand(
            Command::new("serve")
                .alias("s")
                .alias("s")
                .action(|_| Ok(())),
        )
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("alias 's'"), "{err}");
}

#[test]
fn rejects_alias_colliding_with_sibling_name() {
    let err = Command::new("app")
        .subcommand(Command::new("start").action(|_| Ok(())))
        .subcommand(Command::new("serve").alias("start").action(|_| Ok(())))
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("alias 'start'"), "{err}");
}

#[test]
fn rejects_duplicate_action_registration() {
    let err = Command::new("app")
        .action(|_| Ok(()))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("duplicate action"), "{err}");
}

#[test]
fn rejects_duplicate_hook_registration() {
    let err = Command::new("app")
        .pre_run(|_| Ok(()))
        .pre_run(|_| Ok(()))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("duplicate action"), "{err}");
}

#[test]
fn rejects_user_defined_help_flag() {
    let err = Command::new("app")
        .flag(bool_flag("help"))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("--help"), "{err}");
}

#[test]
fn rejects_user_defined_version_flag_when_version_is_set() {
    let err = Command::new("app")
        .version("1.0")
        .flag(bool_flag("version"))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("--version"), "{err}");
}

#[test]
fn rejects_required_together_referencing_unknown_flag() {
    let err = Command::new("app")
        .flag(bool_flag("user"))
        .required_together(["user", "missing"])
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string().contains("unknown flag '--missing'"),
        "{err}"
    );
}

#[test]
fn rejects_one_required_referencing_unknown_flag() {
    let err = Command::new("app")
        .flag(bool_flag("user"))
        .one_required(["user", "missing"])
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string().contains("unknown flag '--missing'"),
        "{err}"
    );
}

#[test]
fn rejects_mutually_exclusive_referencing_unknown_flag() {
    let err = Command::new("app")
        .flag(bool_flag("json"))
        .mutually_exclusive(["json", "missing"])
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string().contains("unknown flag '--missing'"),
        "{err}"
    );
}

#[test]
fn accepts_constraints_referencing_inherited_persistent_flags() {
    Command::new("app")
        .persistent_flag(bool_flag("verbose"))
        .subcommand(
            Command::new("serve")
                .flag(bool_flag("port"))
                .one_required(["verbose", "port"])
                .action(|_| Ok(())),
        )
        .validate()
        .unwrap();
}

#[test]
fn rejects_invalid_default_missing_values() {
    let err = Command::new("app")
        .flag(Flag::new("port", ValueParser::u32()).default_missing_value("not-a-number"))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string()
            .contains("invalid default missing value for '--port'"),
        "{err}"
    );

    let err = Command::new("app")
        .flag(
            Flag::new("format", ValueParser::string())
                .possible_values(["json"])
                .default_missing_value("xml"),
        )
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string()
            .contains("default missing value for '--format' is not one of the possible values"),
        "{err}"
    );
}

#[test]
fn rejects_default_missing_values_on_valueless_flags() {
    let err = Command::new("app")
        .flag(bool_flag("verbose").default_missing_value("true"))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("does not take a value"), "{err}");
}

#[test]
fn rejects_default_value_outside_possible_values() {
    let err = Command::new("app")
        .flag(
            Flag::new("format", ValueParser::string())
                .possible_values(["json", "yaml"])
                .default_value("xml"),
        )
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string()
            .contains("default value for '--format' is not one of the possible values"),
        "{err}"
    );
}

#[test]
fn rejects_empty_constraint_group() {
    let err = Command::new("app")
        .required_together(Vec::<String>::new())
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("cannot be empty"), "{err}");
}

#[test]
fn rejects_repeated_flag_in_constraint() {
    let err = Command::new("app")
        .flag(bool_flag("json"))
        .mutually_exclusive(["json", "json"])
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("repeats '--json'"), "{err}");
}

#[test]
fn rejects_unknown_default_subcommand() {
    let err = Command::new("app")
        .default_subcommand("missing")
        .subcommand(Command::new("serve").action(|_| Ok(())))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string().contains("default subcommand 'missing'"),
        "{err}"
    );
}

#[test]
fn rejects_unknown_command_group() {
    let err = Command::new("app")
        .subcommand(Command::new("serve").in_group("missing").action(|_| Ok(())))
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("unknown group 'missing'"), "{err}");
}

#[test]
fn rejects_command_names_with_path_separators() {
    for name in ["bad/name", "bad\\name"] {
        let err = Command::new(name)
            .action(|_| Ok(()))
            .validate()
            .unwrap_err();
        assert!(err.to_string().contains("path separators"), "{name}: {err}");
    }

    for name in [".", ".."] {
        let err = Command::new(name)
            .action(|_| Ok(()))
            .validate()
            .unwrap_err();
        assert!(err.to_string().contains("'.' or '..'"), "{name}: {err}");
    }
}

#[test]
fn rejects_duplicate_and_empty_aliases_on_root_commands() {
    let err = Command::new("app")
        .alias("a")
        .alias("a")
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();
    assert!(
        err.to_string().contains("duplicate command alias 'a'"),
        "{err}"
    );

    let err = Command::new("app")
        .alias("")
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();
    assert!(
        err.to_string().contains("command alias cannot be empty"),
        "{err}"
    );
}

#[test]
fn rejects_duplicate_command_groups() {
    let err = Command::new("app")
        .group(Group::new("core", "Core"))
        .group(Group::new("core", "Core again"))
        .subcommand(Command::new("serve").action(|_| Ok(())))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string().contains("duplicate command group 'core'"),
        "{err}"
    );
}

#[test]
fn rejects_duplicate_positional_names() {
    let err = Command::new("app")
        .positional(Positional::new("file"))
        .positional(Positional::new("file").optional())
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string()
            .contains("duplicate positional argument 'file'"),
        "{err}"
    );
}

#[test]
fn rejects_empty_flag_name() {
    let err = Command::new("app")
        .flag(bool_flag(""))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string().contains("flag name cannot be empty"),
        "{err}"
    );
}

#[test]
fn rejects_flag_names_with_equals_signs() {
    let err = Command::new("app")
        .flag(bool_flag("mode=fast"))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(err.to_string().contains("cannot contain '='"), "{err}");
}

#[test]
fn rejects_flag_names_with_whitespace() {
    let err = Command::new("app")
        .flag(bool_flag("bad name"))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string().contains("cannot contain whitespace"),
        "{err}"
    );
}

#[test]
fn rejects_empty_positional_name() {
    let err = Command::new("app")
        .positional(Positional::new(""))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        err.to_string().contains("positional name cannot be empty"),
        "{err}"
    );
}
