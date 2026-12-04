use std::sync::{Arc, Mutex};

use zora::{Command, Invocation, Parsed, Positional, args};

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
fn custom_validator_receives_positional_arguments() {
    let seen = Arc::new(Mutex::new(0usize));
    let sink = Arc::clone(&seen);
    let command = runnable("app").args_validator(move |args| {
        *sink.lock().unwrap() = args.len();
        Ok(())
    });

    command.try_parse_from(["app", "a", "b"]).unwrap();

    assert_eq!(*seen.lock().unwrap(), 2);
}

#[test]
fn custom_validator_rejection_is_reported() {
    let command = runnable("app").args_validator(|_| Err("expected a single target".to_owned()));

    let error = command.try_parse_from(["app"]).unwrap_err();

    assert!(
        error.to_string().contains("expected a single target"),
        "{error}"
    );
}

#[test]
fn exact_validator_reports_expected_count() {
    let command = runnable("app").args_validator(args::exact(2));

    command.try_parse_from(["app", "a", "b"]).unwrap();

    let error = command.try_parse_from(["app", "a"]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("expected exactly 2 arguments, got 1"),
        "{error}"
    );
}

#[test]
fn minimum_and_maximum_validators_report_bounds() {
    let min = runnable("app").args_validator(args::min(2));
    let error = min.try_parse_from(["app", "a"]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("expected at least 2 arguments, got 1"),
        "{error}"
    );

    let max = runnable("app").args_validator(args::max(1));
    let error = max.try_parse_from(["app", "a", "b"]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("expected at most 1 arguments, got 2"),
        "{error}"
    );
}

#[test]
fn range_validator_reports_bounds() {
    let command = runnable("app").args_validator(args::range(1, 3));

    command.try_parse_from(["app", "a", "b"]).unwrap();

    let error = command.try_parse_from(["app"]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("expected 1 to 3 arguments, got 0"),
        "{error}"
    );
}

#[test]
fn only_valid_validator_rejects_unknown_values() {
    let command = runnable("app")
        .args_validator(args::only_valid(vec!["json".to_owned(), "yaml".to_owned()]));

    command.try_parse_from(["app", "json"]).unwrap();

    let error = command.try_parse_from(["app", "xml"]).unwrap_err();
    assert!(
        error.to_string().contains("invalid argument 'xml'"),
        "{error}"
    );
}

#[test]
fn match_all_validator_requires_every_allowed_value() {
    let command =
        runnable("app").args_validator(args::match_all(vec!["json".to_owned(), "yaml".to_owned()]));

    command.try_parse_from(["app", "json", "yaml"]).unwrap();

    let error = command.try_parse_from(["app", "json"]).unwrap_err();
    assert!(
        error.to_string().contains("missing argument 'yaml'"),
        "{error}"
    );
}

#[test]
fn custom_validator_overrides_declarative_arity() {
    let command = runnable("app")
        .positional(Positional::new("first"))
        .args_validator(args::arbitrary());

    let invocation = expect_run(command.try_parse_from(["app", "a", "b"]).unwrap());

    assert_eq!(
        invocation.matches().get_positional("first"),
        Some(std::ffi::OsStr::new("a"))
    );
}
