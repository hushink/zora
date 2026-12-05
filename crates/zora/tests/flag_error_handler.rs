use std::sync::{Arc, Mutex};

use zora::{Command, Error, Flag, Parsed, ValueParser};

#[test]
fn rewrites_unknown_flag_errors() {
    let command = Command::new("app")
        .flag(Flag::new("name", ValueParser::string()))
        .flag_error_handler(|_, error| Error::Runtime(format!("custom: {error}").into()))
        .action(|_| Ok(()));

    let error = command.try_parse_from(["app", "--unknown"]).unwrap_err();

    match error {
        Error::Runtime(error) => {
            assert!(
                error
                    .to_string()
                    .contains("custom: unknown flag '--unknown'"),
                "{error}"
            );
        }
        other => panic!("expected a runtime error, got {other:?}"),
    }
}

#[test]
fn rewrites_invalid_flag_value_errors() {
    let command = Command::new("app")
        .flag(Flag::new("port", ValueParser::u16()))
        .flag_error_handler(|command, error| {
            Error::Runtime(format!("{}: {error}", command.name()).into())
        })
        .action(|_| Ok(()));

    let error = command
        .try_parse_from(["app", "--port", "nope"])
        .unwrap_err();

    match error {
        Error::Runtime(error) => {
            let message = error.to_string();
            assert!(
                message.starts_with("app: invalid value 'nope'"),
                "{message}"
            );
        }
        other => panic!("expected a runtime error, got {other:?}"),
    }
}

#[test]
fn leaves_non_flag_errors_alone() {
    let command = Command::new("app")
        .subcommand(Command::new("serve").action(|_| Ok(())))
        .flag_error_handler(|_, _| Error::Runtime("should not be used".into()));

    let error = command.try_parse_from(["app", "missing"]).unwrap_err();

    assert!(matches!(error, Error::Usage(_)), "{error:?}");
}

#[test]
fn handler_receives_the_active_subcommand() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&seen);
    let command = Command::new("app")
        .subcommand(
            Command::new("serve")
                .flag(Flag::new("port", ValueParser::u16()))
                .action(|_| Ok(())),
        )
        .flag_error_handler(move |command, error| {
            sink.lock().unwrap().push(command.name().to_owned());
            error
        });

    let error = command
        .try_parse_from(["app", "serve", "--port", "nope"])
        .unwrap_err();

    assert!(matches!(error, Error::Usage(_)), "{error:?}");
    assert_eq!(*seen.lock().unwrap(), ["serve"]);
}

#[test]
fn handler_preserves_successful_parses() {
    let command = Command::new("app")
        .flag(Flag::new("port", ValueParser::u16()))
        .flag_error_handler(|_, error| error)
        .action(|_| Ok(()));

    assert!(matches!(
        command.try_parse_from(["app", "--port", "8080"]).unwrap(),
        Parsed::Run(_)
    ));
}
