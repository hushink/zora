use std::ffi::OsString;

use zora::{Command, Parsed, Shell};

fn app() -> Command {
    Command::new("app")
        .enable_case_insensitive()
        .subcommand(Command::new("serve").alias("s").action(|_| Ok(())))
}

fn complete(command: &Command, tokens: &[&str]) -> Vec<String> {
    command
        .complete_from(tokens.iter().map(OsString::from))
        .candidates()
        .iter()
        .map(|candidate| candidate.value().to_owned())
        .collect()
}

fn run_path(result: Parsed) -> Vec<String> {
    match result {
        Parsed::Run(invocation) => invocation.path().to_vec(),
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn matches_subcommand_names_case_insensitively() {
    assert_eq!(
        run_path(app().try_parse_from(["app", "SERVE"]).unwrap()),
        ["app", "serve"]
    );
    assert_eq!(
        run_path(app().try_parse_from(["app", "Serve"]).unwrap()),
        ["app", "serve"]
    );
}

#[test]
fn matches_subcommand_aliases_case_insensitively() {
    assert_eq!(
        run_path(app().try_parse_from(["app", "S"]).unwrap()),
        ["app", "serve"]
    );
}

#[test]
fn case_insensitive_prefix_matching() {
    let command = Command::new("app")
        .enable_case_insensitive()
        .enable_prefix_matching()
        .subcommand(Command::new("serve").action(|_| Ok(())));

    assert_eq!(
        run_path(command.try_parse_from(["app", "SER"]).unwrap()),
        ["app", "serve"]
    );
}

#[test]
fn default_subcommand_matches_case_insensitively() {
    let command = Command::new("app")
        .enable_case_insensitive()
        .subcommand(Command::new("serve").action(|_| Ok(())))
        .default_subcommand("SERVE");
    command.validate().unwrap();

    assert_eq!(
        run_path(command.try_parse_from(["app"]).unwrap()),
        ["app", "serve"]
    );
}

#[test]
fn command_path_uses_case_insensitive_matching() {
    let command = app();
    let path = ["APP".to_owned(), "SERVE".to_owned()];

    assert!(command.command_path(&path).is_some());
}

#[test]
fn find_and_configure_use_case_insensitive_matching() {
    let command = Command::new("app")
        .enable_case_insensitive()
        .subcommand(Command::new("serve"));

    assert!(command.find_subcommand("SERVE").is_some());

    let command = command.configure_subcommand("SERVE", |command| command.action(|_| Ok(())));
    command.validate().unwrap();
    assert_eq!(
        run_path(command.try_parse_from(["app", "SERVE"]).unwrap()),
        ["app", "serve"]
    );
}

#[test]
fn builtins_match_case_insensitively() {
    match app().try_parse_from(["app", "HELP", "SERVE"]).unwrap() {
        Parsed::Help { path } => assert_eq!(path, ["app", "serve"]),
        other => panic!("expected help, got {other:?}"),
    }

    match app().try_parse_from(["app", "COMPLETION", "BASH"]).unwrap() {
        Parsed::CompletionScript { shell, .. } => assert_eq!(shell, Shell::Bash),
        other => panic!("expected a completion script, got {other:?}"),
    }
}

#[test]
fn completes_commands_and_help_targets_case_insensitively() {
    assert!(complete(&app(), &["SE"]).contains(&"serve".to_owned()));
    assert!(complete(&app(), &["HELP", "SE"]).contains(&"serve".to_owned()));
    assert!(complete(&app(), &["COMPLETION", ""]).contains(&"bash".to_owned()));
}

#[test]
fn rejects_case_insensitive_command_collisions() {
    let command = Command::new("app")
        .enable_case_insensitive()
        .subcommand(Command::new("serve").action(|_| Ok(())))
        .subcommand(Command::new("SERVE").action(|_| Ok(())));

    let error = command.validate().unwrap_err();

    assert!(
        error.to_string().contains("duplicate subcommand"),
        "{error}"
    );
}

#[test]
fn case_sensitive_matching_remains_the_default() {
    let command = Command::new("app").subcommand(Command::new("serve").action(|_| Ok(())));

    let error = command.try_parse_from(["app", "SERVE"]).unwrap_err();

    assert!(error.to_string().contains("unknown command"), "{error}");
}
