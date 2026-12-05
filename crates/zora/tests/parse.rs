use std::ffi::OsStr;

use zora::{Command, Flag, Invocation, Parsed, Positional, ValueParser};

fn bool_flag(name: &str) -> Flag {
    Flag::new(name, ValueParser::bool())
}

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
fn unknown_flags_are_collected_when_allowed() {
    let command = runnable("app")
        .allow_unknown_flags()
        .flag(Flag::new("verbose", ValueParser::bool()).short('v'))
        .positional(Positional::new("args").num_args(0..));

    let invocation = expect_run(
        command
            .try_parse_from(["app", "-v", "--unknown", "--other=1", "-x", "value"])
            .unwrap(),
    );

    assert!(invocation.matches().get_flag("verbose"));
    let args: Vec<String> = invocation
        .matches()
        .get_positional_many("args")
        .iter()
        .map(|value| value.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args, ["--unknown", "--other=1", "-x", "value"]);
}

#[test]
fn mixed_unknown_short_clusters_are_collected_whole() {
    let command = runnable("app")
        .allow_unknown_flags()
        .flag(Flag::new("verbose", ValueParser::bool()).short('v'))
        .positional(Positional::new("args").num_args(0..));

    let invocation = expect_run(command.try_parse_from(["app", "-vx"]).unwrap());

    assert!(!invocation.matches().get_flag("verbose"));
    let args: Vec<String> = invocation
        .matches()
        .get_positional_many("args")
        .iter()
        .map(|value| value.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args, ["-vx"]);
}

#[test]
fn unknown_flags_are_ignored_when_enabled() {
    let command = runnable("app")
        .ignore_unknown_flags()
        .flag(Flag::new("verbose", ValueParser::bool()).short('v'))
        .positional(Positional::new("file").optional());

    let invocation = expect_run(
        command
            .try_parse_from(["app", "-v", "--unknown", "--other=1", "-x", "file.txt"])
            .unwrap(),
    );

    assert!(invocation.matches().get_flag("verbose"));
    assert_eq!(
        invocation.matches().get_positional("file"),
        Some(OsStr::new("file.txt"))
    );
}

#[test]
fn unknown_short_cluster_is_ignored_whole() {
    let command = runnable("app")
        .ignore_unknown_flags()
        .flag(Flag::new("verbose", ValueParser::bool()).short('v'))
        .positional(Positional::new("args").num_args(0..));

    let invocation = expect_run(command.try_parse_from(["app", "-vx"]).unwrap());

    assert!(!invocation.matches().get_flag("verbose"));
    assert!(invocation.matches().get_positional_many("args").is_empty());
}

#[test]
fn negative_numbers_remain_positionals_with_ignored_unknown_flags() {
    let command = runnable("app")
        .ignore_unknown_flags()
        .positional(Positional::new("number"));

    let invocation = expect_run(command.try_parse_from(["app", "-5"]).unwrap());

    assert_eq!(
        invocation.matches().get_positional("number"),
        Some(OsStr::new("-5"))
    );
}

#[test]
fn allow_and_ignore_unknown_flags_conflict() {
    let error = runnable("app")
        .allow_unknown_flags()
        .ignore_unknown_flags()
        .validate()
        .unwrap_err();

    assert!(
        error.to_string().contains("cannot be used together"),
        "{error}"
    );
}

#[test]
fn disabled_flag_parsing_collects_raw_arguments() {
    let command = runnable("app").subcommand(
        Command::new("exec")
            .disable_flag_parsing()
            .positional(Positional::new("args").num_args(0..))
            .action(|_| Ok(())),
    );

    let invocation = expect_run(
        command
            .try_parse_from(["app", "exec", "--foo", "bar", "--", "baz", "-x"])
            .unwrap(),
    );

    assert_eq!(invocation.path(), ["app", "exec"]);
    let args: Vec<String> = invocation
        .matches()
        .get_positional_many("args")
        .iter()
        .map(|value| value.to_string_lossy().into_owned())
        .collect();
    assert_eq!(args, ["--foo", "bar", "--", "baz", "-x"]);
}

#[test]
fn optional_value_flag_uses_missing_value_without_consuming_next_token() {
    let command = runnable("app")
        .flag(Flag::new("color", ValueParser::string()).default_missing_value("auto"))
        .positional(Positional::new("file"));

    let invocation = expect_run(
        command
            .try_parse_from(["app", "--color", "input.txt"])
            .unwrap(),
    );

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("color")
            .map(String::as_str),
        Some("auto")
    );
    assert_eq!(
        invocation
            .matches()
            .get_positional("file")
            .map(|value| value.to_string_lossy().into_owned()),
        Some("input.txt".to_owned())
    );
}

#[test]
fn optional_value_flag_accepts_inline_and_short_values() {
    let command = runnable("app")
        .flag(
            Flag::new("color", ValueParser::string())
                .short('c')
                .default_missing_value("auto"),
        )
        .positional(Positional::new("file").optional());

    let invocation = expect_run(command.try_parse_from(["app", "--color=never"]).unwrap());
    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("color")
            .map(String::as_str),
        Some("never")
    );

    let invocation = expect_run(command.try_parse_from(["app", "-c", "input.txt"]).unwrap());
    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("color")
            .map(String::as_str),
        Some("auto")
    );
    assert_eq!(
        invocation
            .matches()
            .get_positional("file")
            .map(|value| value.to_string_lossy().into_owned()),
        Some("input.txt".to_owned())
    );

    let invocation = expect_run(command.try_parse_from(["app", "-cnever"]).unwrap());
    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("color")
            .map(String::as_str),
        Some("never")
    );
}

#[test]
fn dispatches_default_subcommand_when_no_arguments() {
    let command = Command::new("app")
        .default_subcommand("serve")
        .subcommand(Command::new("serve").action(|_| Ok(())))
        .subcommand(Command::new("status").action(|_| Ok(())));

    let invocation = expect_run(command.try_parse_from(["app"]).unwrap());

    assert_eq!(invocation.path(), ["app", "serve"]);
}

#[test]
fn explicit_subcommand_overrides_default_subcommand() {
    let command = Command::new("app")
        .default_subcommand("serve")
        .subcommand(Command::new("serve").action(|_| Ok(())))
        .subcommand(Command::new("status").action(|_| Ok(())));

    let invocation = expect_run(command.try_parse_from(["app", "status"]).unwrap());

    assert_eq!(invocation.path(), ["app", "status"]);
}

#[test]
fn records_args_len_at_dash() {
    let command = runnable("app")
        .flag(bool_flag("verbose"))
        .positional(Positional::new("files").num_args(0..));

    let invocation = expect_run(
        command
            .try_parse_from(["app", "one", "--verbose", "two", "--", "--three"])
            .unwrap(),
    );

    assert_eq!(invocation.matches().args_len_at_dash(), Some(2));
}

#[test]
fn args_len_at_dash_is_none_without_terminator() {
    let command = runnable("app").positional(Positional::new("files").num_args(0..));

    let invocation = expect_run(command.try_parse_from(["app", "one"]).unwrap());

    assert_eq!(invocation.matches().args_len_at_dash(), None);
}

#[test]
fn parses_long_boolean_flag() {
    let command = runnable("app").flag(bool_flag("verbose"));

    let invocation = expect_run(command.try_parse_from(["app", "--verbose"]).unwrap());

    assert!(invocation.matches().get_flag("verbose"));
}

#[test]
fn parses_short_boolean_flag() {
    let command = runnable("app").flag(bool_flag("verbose").short('v'));

    let invocation = expect_run(command.try_parse_from(["app", "-v"]).unwrap());

    assert!(invocation.matches().get_flag("verbose"));
}

#[test]
fn parses_combined_short_flags() {
    let command = runnable("app")
        .flag(bool_flag("all").short('a'))
        .flag(bool_flag("brief").short('b'))
        .flag(bool_flag("color").short('c'));

    let invocation = expect_run(command.try_parse_from(["app", "-abc"]).unwrap());

    assert!(invocation.matches().get_flag("all"));
    assert!(invocation.matches().get_flag("brief"));
    assert!(invocation.matches().get_flag("color"));
}

#[test]
fn boolean_flag_defaults_to_false() {
    let command = runnable("app").flag(bool_flag("verbose"));

    let invocation = expect_run(command.try_parse_from(["app"]).unwrap());

    assert!(!invocation.matches().get_flag("verbose"));
}

#[test]
fn parses_explicit_boolean_value() {
    let command = runnable("app").flag(bool_flag("verbose"));

    let invocation = expect_run(command.try_parse_from(["app", "--verbose=false"]).unwrap());

    assert!(!invocation.matches().get_flag("verbose"));
}

#[test]
fn resolves_subcommand_and_path() {
    let command = Command::new("app").subcommand(runnable("serve"));

    let invocation = expect_run(command.try_parse_from(["app", "serve"]).unwrap());

    assert_eq!(invocation.path(), ["app", "serve"]);
}

#[test]
fn persistent_flag_is_inherited_by_subcommand() {
    let command = Command::new("app")
        .persistent_flag(bool_flag("verbose").short('v'))
        .subcommand(runnable("serve"));

    let invocation = expect_run(command.try_parse_from(["app", "serve", "-v"]).unwrap());

    assert!(invocation.matches().get_flag("verbose"));
}

#[test]
fn parent_local_flag_works_before_subcommand_but_not_after() {
    let command = Command::new("app")
        .flag(bool_flag("root-only"))
        .subcommand(runnable("serve"));

    let invocation = expect_run(
        command
            .try_parse_from(["app", "--root-only", "serve"])
            .unwrap(),
    );
    assert!(invocation.matches().get_flag("root-only"));

    let error = command
        .try_parse_from(["app", "serve", "--root-only"])
        .unwrap_err();
    assert!(
        error.to_string().contains("unknown flag '--root-only'"),
        "{error}"
    );
}

#[test]
fn double_dash_terminates_flag_parsing() {
    let command = runnable("app")
        .flag(bool_flag("verbose"))
        .positional(Positional::new("value"));

    let invocation = expect_run(command.try_parse_from(["app", "--", "--verbose"]).unwrap());

    assert!(!invocation.matches().get_flag("verbose"));
    assert_eq!(
        invocation.matches().get_positional("value"),
        Some(std::ffi::OsStr::new("--verbose"))
    );
}

#[test]
fn flags_and_positionals_are_interspersed() {
    let command = runnable("app")
        .flag(bool_flag("verbose"))
        .positional(Positional::new("first"))
        .positional(Positional::new("second"));

    let invocation = expect_run(
        command
            .try_parse_from(["app", "one", "--verbose", "two"])
            .unwrap(),
    );

    assert!(invocation.matches().get_flag("verbose"));
    assert_eq!(
        invocation.matches().get_positional("first"),
        Some(std::ffi::OsStr::new("one"))
    );
    assert_eq!(
        invocation.matches().get_positional("second"),
        Some(std::ffi::OsStr::new("two"))
    );
}

#[test]
fn missing_required_positional_is_reported() {
    let command = runnable("app").positional(Positional::new("file"));

    let error = command.try_parse_from(["app"]).unwrap_err();

    assert!(
        error.to_string().contains("required argument '<file>'"),
        "{error}"
    );
}

#[test]
fn extra_positional_is_reported() {
    let command = runnable("app").positional(Positional::new("file"));

    let error = command.try_parse_from(["app", "a", "b"]).unwrap_err();

    assert!(
        error.to_string().contains("unexpected argument 'b'"),
        "{error}"
    );
}

#[test]
fn unknown_flag_is_reported() {
    let command = runnable("app");

    let error = command.try_parse_from(["app", "--nope"]).unwrap_err();

    assert!(
        error.to_string().contains("unknown flag '--nope'"),
        "{error}"
    );
}

#[test]
fn unknown_command_is_reported() {
    let command = Command::new("app").subcommand(runnable("serve"));

    let error = command.try_parse_from(["app", "nope"]).unwrap_err();

    assert!(
        error.to_string().contains("unknown command 'nope'"),
        "{error}"
    );
}

#[test]
fn negative_number_is_treated_as_positional() {
    let command = runnable("app").positional(Positional::new("number"));

    let invocation = expect_run(command.try_parse_from(["app", "-1"]).unwrap());

    assert_eq!(
        invocation.matches().get_positional("number"),
        Some(std::ffi::OsStr::new("-1"))
    );
}

#[test]
fn bare_non_runnable_parent_requests_help() {
    let command = Command::new("app").subcommand(runnable("serve"));

    match command.try_parse_from(["app"]).unwrap() {
        Parsed::Help { path } => assert_eq!(path, ["app"]),
        other => panic!("expected help, got {other:?}"),
    }
}
