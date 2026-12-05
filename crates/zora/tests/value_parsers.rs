use std::ffi::OsString;
use std::path::PathBuf;
use std::str::FromStr;

use zora::{Command, Flag, Invocation, Parsed, ValueParser};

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
fn parses_path_values() {
    let command = runnable("app").flag(Flag::new("output", ValueParser::path()));

    let invocation = expect_run(
        command
            .try_parse_from(["app", "--output", "out.txt"])
            .unwrap(),
    );

    assert_eq!(
        invocation.matches().get_one::<PathBuf>("output"),
        Some(&PathBuf::from("out.txt"))
    );
}

#[test]
fn parses_os_string_values() {
    let command = runnable("app").flag(Flag::new("name", ValueParser::os_string()));

    let invocation = expect_run(command.try_parse_from(["app", "--name", "abc"]).unwrap());

    assert_eq!(
        invocation.matches().get_one::<OsString>("name"),
        Some(&OsString::from("abc"))
    );
}

#[test]
fn parses_signed_and_float_values() {
    let command = runnable("app")
        .flag(Flag::new("offset", ValueParser::i64()))
        .flag(Flag::new("ratio", ValueParser::f64()));

    let invocation = expect_run(
        command
            .try_parse_from(["app", "--offset", "-5", "--ratio", "0.5"])
            .unwrap(),
    );

    assert_eq!(
        invocation.matches().get_one::<i64>("offset").copied(),
        Some(-5)
    );
    assert_eq!(
        invocation.matches().get_one::<f64>("ratio").copied(),
        Some(0.5)
    );
}

#[test]
fn parses_char_values() {
    let command = runnable("app").flag(Flag::new("separator", ValueParser::char()));

    let invocation = expect_run(command.try_parse_from(["app", "--separator", ","]).unwrap());
    assert_eq!(
        invocation.matches().get_one::<char>("separator").copied(),
        Some(',')
    );

    for invalid in ["ab", ""] {
        let error = command
            .try_parse_from(["app", "--separator", invalid])
            .unwrap_err();
        assert!(
            error.to_string().contains("single character"),
            "{invalid}: {error}"
        );
    }
}

#[test]
fn parses_128_bit_integers() {
    let command = runnable("app")
        .flag(Flag::new("big", ValueParser::u128()))
        .flag(Flag::new("signed", ValueParser::i128()));

    let invocation = expect_run(
        command
            .try_parse_from([
                "app",
                "--big",
                "340282366920938463463374607431768211455",
                "--signed",
                "-170141183460469231731687303715884105728",
            ])
            .unwrap(),
    );

    assert_eq!(
        invocation.matches().get_one::<u128>("big").copied(),
        Some(u128::MAX)
    );
    assert_eq!(
        invocation.matches().get_one::<i128>("signed").copied(),
        Some(i128::MIN)
    );
}

#[test]
fn parses_custom_from_str_values() {
    #[derive(Debug, PartialEq)]
    enum Mode {
        Fast,
        Slow,
    }

    impl FromStr for Mode {
        type Err = String;

        fn from_str(value: &str) -> Result<Self, Self::Err> {
            match value {
                "fast" => Ok(Self::Fast),
                "slow" => Ok(Self::Slow),
                other => Err(format!("unknown mode '{other}'")),
            }
        }
    }

    let command = runnable("app").flag(Flag::new("mode", ValueParser::from_str::<Mode>()));

    let invocation = expect_run(command.try_parse_from(["app", "--mode", "fast"]).unwrap());
    assert_eq!(
        invocation.matches().get_one::<Mode>("mode"),
        Some(&Mode::Fast)
    );

    let error = command
        .try_parse_from(["app", "--mode", "bogus"])
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("invalid value 'bogus' for '--mode'"),
        "{error}"
    );
}

#[test]
fn try_get_one_reports_type_mismatch() {
    let command = runnable("app").flag(Flag::new("name", ValueParser::string()));

    let invocation = expect_run(command.try_parse_from(["app", "--name", "alice"]).unwrap());

    assert_eq!(
        invocation
            .matches()
            .try_get_one::<String>("name")
            .unwrap()
            .map(String::as_str),
        Some("alice")
    );

    let error = invocation.matches().try_get_one::<u32>("name").unwrap_err();
    assert!(error.to_string().contains("different type"), "{error}");
}

#[test]
fn try_get_one_returns_none_for_absent_flag() {
    let command = runnable("app").flag(Flag::new("name", ValueParser::string()));

    let invocation = expect_run(command.try_parse_from(["app"]).unwrap());

    assert!(
        invocation
            .matches()
            .try_get_one::<String>("name")
            .unwrap()
            .is_none()
    );
}
