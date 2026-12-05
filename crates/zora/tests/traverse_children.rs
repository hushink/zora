use std::ffi::OsString;

use zora::{Command, Flag, Parsed, ValueParser};

fn invocation(command: &Command, args: &[&str]) -> zora::Invocation {
    match command.try_parse_from(args.iter().copied()).unwrap() {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn parent_local_flags_are_unknown_after_subcommands_by_default() {
    let command = Command::new("app")
        .flag(Flag::new("verbose", ValueParser::bool()))
        .subcommand(Command::new("serve").action(|_| Ok(())));

    let error = command
        .try_parse_from(["app", "serve", "--verbose"])
        .unwrap_err();

    assert!(error.to_string().contains("unknown flag"), "{error}");
}

#[test]
fn traverse_children_allows_parent_local_flags() {
    let command = Command::new("app")
        .traverse_children()
        .flag(Flag::new("verbose", ValueParser::bool()))
        .subcommand(Command::new("serve").action(|_| Ok(())));

    let invocation = invocation(&command, &["app", "serve", "--verbose"]);

    assert!(invocation.matches().get_flag("verbose"));
}

#[test]
fn traverses_multiple_levels() {
    let command = Command::new("app")
        .traverse_children()
        .flag(Flag::new("verbose", ValueParser::bool()))
        .subcommand(
            Command::new("serve")
                .traverse_children()
                .flag(Flag::new("debug", ValueParser::bool()))
                .subcommand(Command::new("start").action(|_| Ok(()))),
        );

    let invocation = invocation(&command, &["app", "serve", "start", "--verbose", "--debug"]);

    assert!(invocation.matches().get_flag("verbose"));
    assert!(invocation.matches().get_flag("debug"));
}

#[test]
fn completion_offers_ancestor_local_flags() {
    let command = Command::new("app")
        .traverse_children()
        .flag(Flag::new("verbose", ValueParser::bool()).help("Verbose"))
        .subcommand(Command::new("serve").action(|_| Ok(())));

    let result = command.complete_from(["serve", "--"].map(OsString::from));

    assert!(
        result
            .candidates()
            .iter()
            .any(|candidate| candidate.value() == "--verbose"),
        "{:?}",
        result.candidates()
    );
}

#[test]
fn persistent_flags_are_still_inherited_without_traversal() {
    let command = Command::new("app")
        .persistent_flag(Flag::new("verbose", ValueParser::bool()))
        .subcommand(Command::new("serve").action(|_| Ok(())));

    let invocation = invocation(&command, &["app", "serve", "--verbose"]);

    assert!(invocation.matches().get_flag("verbose"));
}
