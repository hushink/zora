use std::ffi::OsString;
use std::sync::{Arc, Mutex};

use zora::{Candidate, Command, CompletionResult, Directive, Flag, Positional, ValueParser};

fn complete(command: &Command, tokens: &[&str]) -> CompletionResult {
    command.complete_from(tokens.iter().map(|token| OsString::from(*token)))
}

fn values(result: &CompletionResult) -> Vec<&str> {
    result.candidates().iter().map(Candidate::value).collect()
}

#[test]
fn command_callback_returns_children() {
    let command = Command::new("app").subcommand(
        Command::new("deploy")
            .complete_children(|context| {
                CompletionResult::new(
                    vec![Candidate::new(format!("{}-child", context.partial()))],
                    Directive::Default,
                )
            })
            .action(|_| Ok(())),
    );

    let result = complete(&command, &["deploy", "x"]);

    assert_eq!(values(&result), ["x-child"]);
}

#[test]
fn flag_callback_completes_values() {
    let command = Command::new("app")
        .flag(
            Flag::new("profile", ValueParser::string()).complete_values(|context| {
                CompletionResult::new(
                    vec![Candidate::new(format!("{}-profile", context.partial()))],
                    Directive::Default,
                )
            }),
        )
        .action(|_| Ok(()));

    let result = complete(&command, &["--profile", "st"]);

    assert_eq!(values(&result), ["st-profile"]);
}

#[test]
fn positional_callback_completes_values() {
    let command = Command::new("app")
        .positional(Positional::new("target").complete_values(|context| {
            CompletionResult::new(
                vec![Candidate::new(format!("{}-target", context.partial()))],
                Directive::Default,
            )
        }))
        .action(|_| Ok(()));

    let result = complete(&command, &["ho"]);

    assert_eq!(values(&result), ["ho-target"]);
}

#[test]
fn callback_receives_command_path() {
    let seen = Arc::new(Mutex::new(String::new()));
    let sink = Arc::clone(&seen);
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .complete_children(move |context| {
                *sink.lock().unwrap() = context.command_path().join(" ");
                CompletionResult::new(Vec::new(), Directive::Default)
            })
            .action(|_| Ok(())),
    );

    complete(&command, &["serve", ""]);

    assert_eq!(*seen.lock().unwrap(), "app serve");
}

#[test]
fn callback_can_request_a_directive() {
    let command = Command::new("app")
        .flag(
            Flag::new("profile", ValueParser::string())
                .complete_values(|_| CompletionResult::new(Vec::new(), Directive::NoFileComp)),
        )
        .action(|_| Ok(()));

    let result = complete(&command, &["--profile", ""]);

    assert_eq!(result.directive(), &Directive::NoFileComp);
}

#[test]
fn flag_callback_overrides_possible_values() {
    let command = Command::new("app")
        .flag(
            Flag::new("format", ValueParser::string())
                .possible_values(["json"])
                .complete_values(|_| {
                    CompletionResult::new(vec![Candidate::new("dynamic")], Directive::Default)
                }),
        )
        .action(|_| Ok(()));

    let result = complete(&command, &["--format", ""]);

    assert_eq!(values(&result), ["dynamic"]);
}
