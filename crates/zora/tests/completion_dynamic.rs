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
fn callback_can_return_active_help() {
    let command = Command::new("app").subcommand(
        Command::new("deploy")
            .complete_children(|_| {
                CompletionResult::new(vec![Candidate::new("blue")], Directive::Default)
                    .with_active_help("pick a color")
            })
            .action(|_| Ok(())),
    );

    let result = complete(&command, &["deploy", ""]);

    assert_eq!(result.active_help(), ["pick a color"]);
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

fn recording_command(seen: Arc<Mutex<Vec<Option<String>>>>) -> Command {
    Command::new("app")
        .flag(Flag::new("env", ValueParser::string()).short('e'))
        .flag(
            Flag::new("target", ValueParser::string()).complete_values(move |context| {
                seen.lock().unwrap().push(
                    context
                        .flag_value("env")
                        .map(|value| value.to_string_lossy().into_owned()),
                );
                CompletionResult::new(Vec::new(), Directive::Default)
            }),
        )
        .action(|_| Ok(()))
}

#[test]
fn completes_possible_values_for_pending_flags() {
    let command = Command::new("app")
        .flag(
            Flag::new("format", ValueParser::string())
                .short('f')
                .possible_values(["json", "yaml"]),
        )
        .action(|_| Ok(()));

    assert_eq!(
        values(&complete(&command, &["--format", ""])),
        ["json", "yaml"]
    );
    assert_eq!(values(&complete(&command, &["--format", "j"])), ["json"]);
    assert_eq!(values(&complete(&command, &["-f", "y"])), ["yaml"]);
}

#[test]
fn completes_values_after_inline_equals() {
    let command = Command::new("app")
        .flag(Flag::new("format", ValueParser::string()).possible_values(["json", "yaml"]))
        .flag(
            Flag::new("output", ValueParser::string()).complete_values(|context| {
                CompletionResult::new(
                    vec![Candidate::new(format!("{}-out", context.partial()))],
                    Directive::Default,
                )
            }),
        )
        .action(|_| Ok(()));

    assert_eq!(values(&complete(&command, &["--format=j"])), ["json"]);
    assert_eq!(
        values(&complete(&command, &["--format="])),
        ["json", "yaml"]
    );
    assert_eq!(values(&complete(&command, &["--output=st"])), ["st-out"]);
}

#[test]
fn short_inline_values_use_callbacks() {
    let command = Command::new("app")
        .flag(
            Flag::new("output", ValueParser::string())
                .short('o')
                .complete_values(|context| {
                    CompletionResult::new(
                        vec![Candidate::new(format!("{}-out", context.partial()))],
                        Directive::Default,
                    )
                }),
        )
        .action(|_| Ok(()));

    assert_eq!(values(&complete(&command, &["-o=st"])), ["st-out"]);
}

#[test]
fn callback_receives_prior_flag_values() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let command = recording_command(Arc::clone(&seen));

    complete(&command, &["--env", "prod", "--target", ""]);
    complete(&command, &["--env=staging", "--target", ""]);
    complete(&command, &["-e", "dev", "--target", ""]);
    complete(&command, &["-e=qa", "--target", ""]);
    complete(&command, &["-eattached", "--target", ""]);

    assert_eq!(
        *seen.lock().unwrap(),
        [
            Some("prod".to_owned()),
            Some("staging".to_owned()),
            Some("dev".to_owned()),
            Some("qa".to_owned()),
            Some("attached".to_owned()),
        ]
    );
}

#[test]
fn callback_reports_all_flag_values_and_presence() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    let command = Command::new("app")
        .flag(Flag::new("env", ValueParser::string()))
        .flag(Flag::new("verbose", ValueParser::bool()))
        .flag(
            Flag::new("target", ValueParser::string()).complete_values(move |context| {
                let values: Vec<String> = context
                    .flag_values("env")
                    .iter()
                    .map(|value| value.to_string_lossy().into_owned())
                    .collect();
                sink.lock()
                    .unwrap()
                    .push((values, context.flag_present("verbose")));
                CompletionResult::new(Vec::new(), Directive::Default)
            }),
        )
        .action(|_| Ok(()));

    complete(
        &command,
        &["--env", "a", "--env", "b", "--verbose", "--target", ""],
    );

    assert_eq!(
        *seen.lock().unwrap(),
        [(vec!["a".to_owned(), "b".to_owned()], true)]
    );
}
