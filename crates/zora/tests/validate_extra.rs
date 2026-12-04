use zora::{Command, Flag, ValueParser};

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
