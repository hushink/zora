use std::fmt;
use std::io;
use std::sync::{Arc, Mutex};

use zora::{Command, ExitCode, Flag, Outcome, Parsed, RuntimeError, ValueParser};

fn run(command: &Command, args: &[&str]) -> (ExitCode, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = command.run_with_io(args.iter().copied(), &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn version_flag_requests_version() {
    let command = Command::new("app").version("1.2.3").action(|_| Ok(()));

    assert!(matches!(
        command.try_parse_from(["app", "--version"]).unwrap(),
        Parsed::Version
    ));
    assert!(matches!(
        command.try_parse_from(["app", "-V"]).unwrap(),
        Parsed::Version
    ));
}

#[test]
fn version_flag_is_unknown_when_version_is_unset() {
    let command = Command::new("app").action(|_| Ok(()));

    let error = command.try_parse_from(["app", "--version"]).unwrap_err();

    assert!(
        error.to_string().contains("unknown flag '--version'"),
        "{error}"
    );
}

#[test]
fn version_flag_requests_subcommand_version() {
    let command = Command::new("app")
        .version("1.0")
        .subcommand(Command::new("serve").version("2.0").action(|_| Ok(())));

    match command
        .try_parse_from(["app", "serve", "--version"])
        .unwrap()
    {
        Parsed::VersionForPath { path } => assert_eq!(path, ["app", "serve"]),
        other => panic!("expected subcommand version, got {other:?}"),
    }
    match command.try_parse_from(["app", "serve", "-V"]).unwrap() {
        Parsed::VersionForPath { path } => assert_eq!(path, ["app", "serve"]),
        other => panic!("expected subcommand version, got {other:?}"),
    }
}

#[test]
fn subcommand_without_version_rejects_version_flag() {
    let command = Command::new("app")
        .version("1.0")
        .subcommand(Command::new("serve").action(|_| Ok(())));

    let error = command
        .try_parse_from(["app", "serve", "--version"])
        .unwrap_err();

    assert!(
        error.to_string().contains("unknown flag '--version'"),
        "{error}"
    );
}

#[test]
fn run_with_io_prints_subcommand_version() {
    let command = Command::new("app")
        .version("1.0")
        .subcommand(Command::new("serve").version("2.0").action(|_| Ok(())));

    let (code, out, err) = run(&command, &["app", "serve", "--version"]);

    assert_eq!(code.code(), 0, "{err}");
    assert_eq!(out, "app serve 2.0\n");
    assert!(err.is_empty(), "{err}");
}

#[test]
fn try_run_reports_subcommand_version() {
    let command = Command::new("app")
        .version("1.0")
        .subcommand(Command::new("serve").version("2.0").action(|_| Ok(())));

    assert_eq!(
        command.try_run_from(["app", "serve", "--version"]).unwrap(),
        Outcome::VersionForPath {
            path: vec!["app".to_owned(), "serve".to_owned()],
        }
    );
}

#[test]
fn renders_version_line() {
    let command = Command::new("app").version("1.2.3");

    let mut output = Vec::new();
    command.render_version_to(&mut output).unwrap();

    assert_eq!(String::from_utf8(output).unwrap(), "app 1.2.3\n");
}

#[test]
fn run_with_io_prints_help_and_succeeds() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    let (code, out, err) = run(&command, &["app", "--help"]);

    assert_eq!(code, ExitCode::SUCCESS);
    assert!(out.contains("Usage:"), "{out}");
    assert!(err.is_empty(), "{err}");
}

#[test]
fn run_with_io_prints_version_and_succeeds() {
    let command = Command::new("app").version("1.2.3").action(|_| Ok(()));

    let (code, out, err) = run(&command, &["app", "--version"]);

    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(out, "app 1.2.3\n");
    assert!(err.is_empty(), "{err}");
}

#[test]
fn run_with_io_executes_action_and_succeeds() {
    let ran = Arc::new(Mutex::new(false));
    let flag = Arc::clone(&ran);
    let command = Command::new("app").action(move |_| {
        *flag.lock().unwrap() = true;
        Ok(())
    });

    let (code, out, err) = run(&command, &["app"]);

    assert_eq!(code, ExitCode::SUCCESS);
    assert!(out.is_empty(), "{out}");
    assert!(err.is_empty(), "{err}");
    assert!(*ran.lock().unwrap());
}

#[test]
fn run_with_io_prints_usage_error_and_returns_usage_code() {
    let command = Command::new("app").action(|_| Ok(()));

    let (code, out, err) = run(&command, &["app", "--nope"]);

    assert_eq!(code, ExitCode::USAGE);
    assert_eq!(code.code(), 2);
    assert!(out.is_empty(), "{out}");
    assert_eq!(err, "error: unknown flag '--nope'\nUsage: app [flags]\n");
}

#[test]
fn run_with_io_prints_target_usage_for_subcommands() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .flag(Flag::new("port", ValueParser::u32()))
            .action(|_| Ok(())),
    );

    let (_, _, err) = run(&command, &["app", "serve", "--nope"]);

    assert!(err.contains("Usage: app serve"), "{err}");
}

#[test]
fn run_with_io_uses_custom_runtime_exit_code() {
    let command =
        Command::new("app").action(|_| Err(RuntimeError::new("boom").with_exit_code(7u8).into()));

    let (code, out, err) = run(&command, &["app"]);

    assert_eq!(code, ExitCode::from(7));
    assert!(out.is_empty(), "{out}");
    assert_eq!(err, "error: boom\n");
}

#[test]
fn run_with_io_prints_error_cause_chain() {
    #[derive(Debug)]
    struct Outer(io::Error);

    impl fmt::Display for Outer {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("outer")
        }
    }

    impl std::error::Error for Outer {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            Some(&self.0)
        }
    }

    let command = Command::new("app")
        .action(|_| Err(RuntimeError::new(Outer(io::Error::other("inner"))).into()));

    let (_, _, err) = run(&command, &["app"]);

    assert_eq!(err, "error: outer\ncaused by: inner\n");
}

#[test]
fn silence_errors_suppresses_all_error_output() {
    let command = Command::new("app")
        .silence_errors()
        .action(|_| Err(RuntimeError::new("boom").into()));

    let (code, out, err) = run(&command, &["app"]);

    assert_eq!(code.code(), 1);
    assert!(out.is_empty(), "{out}");
    assert!(err.is_empty(), "{err}");
}

#[test]
fn silence_errors_preserves_custom_exit_code() {
    let command = Command::new("app")
        .silence_errors()
        .action(|_| Err(RuntimeError::new("boom").with_exit_code(7u8).into()));

    let (code, out, err) = run(&command, &["app"]);

    assert_eq!(code.code(), 7);
    assert!(out.is_empty(), "{out}");
    assert!(err.is_empty(), "{err}");
}

#[test]
fn silence_usage_prints_error_without_usage() {
    let command = Command::new("app").silence_usage().action(|_| Ok(()));

    let (code, out, err) = run(&command, &["app", "--nope"]);

    assert_eq!(code.code(), 2);
    assert!(out.is_empty(), "{out}");
    assert_eq!(err, "error: unknown flag '--nope'\n");
}

#[test]
fn silence_usage_keeps_runtime_causes() {
    #[derive(Debug)]
    struct Outer(io::Error);

    impl fmt::Display for Outer {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("outer")
        }
    }

    impl std::error::Error for Outer {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            Some(&self.0)
        }
    }

    let command = Command::new("app")
        .silence_usage()
        .action(|_| Err(RuntimeError::new(Outer(io::Error::other("inner"))).into()));

    let (_, _, err) = run(&command, &["app"]);

    assert_eq!(err, "error: outer\ncaused by: inner\n");
}

#[test]
fn try_run_from_executes_action_and_returns_success() {
    let ran = Arc::new(Mutex::new(false));
    let flag = Arc::clone(&ran);
    let command = Command::new("app").action(move |_| {
        *flag.lock().unwrap() = true;
        Ok(())
    });

    match command.try_run_from(["app"]).unwrap() {
        Outcome::Success => {}
        other => panic!("expected success, got {other:?}"),
    }
    assert!(*ran.lock().unwrap());
}

#[test]
fn try_run_from_reports_help_without_output() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    match command.try_run_from(["app", "--help"]).unwrap() {
        Outcome::Help { path } => assert_eq!(path, ["app"]),
        other => panic!("expected help outcome, got {other:?}"),
    }
}
