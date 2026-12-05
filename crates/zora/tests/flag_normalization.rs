use std::ffi::OsString;

use zora::{Command, Flag, Parsed, ValueParser};

fn normalized() -> Command {
    Command::new("app")
        .enable_flag_normalization()
        .flag(Flag::new("output-dir", ValueParser::string()))
        .action(|_| Ok(()))
}

#[test]
fn parses_underscore_and_hyphen_spellings() {
    let command = normalized();

    for args in [
        ["app", "--output-dir", "dist"],
        ["app", "--output_dir", "dist"],
    ] {
        match command.try_parse_from(args).unwrap() {
            Parsed::Run(invocation) => {
                assert_eq!(
                    invocation.matches().get_one::<String>("output-dir"),
                    Some(&"dist".to_owned())
                );
            }
            other => panic!("expected a runnable invocation, got {other:?}"),
        }
    }
}

#[test]
fn normalizes_long_aliases() {
    let command = Command::new("app")
        .enable_flag_normalization()
        .flag(Flag::new("output-dir", ValueParser::string()).alias("out_dir"))
        .action(|_| Ok(()));

    match command
        .try_parse_from(["app", "--out-dir", "dist"])
        .unwrap()
    {
        Parsed::Run(invocation) => {
            assert_eq!(
                invocation.matches().get_one::<String>("output-dir"),
                Some(&"dist".to_owned())
            );
        }
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn completes_normalized_flag_names() {
    let result = normalized().complete_from(["--output_"].map(OsString::from));

    assert!(
        result
            .candidates()
            .iter()
            .any(|candidate| candidate.value() == "--output-dir"),
        "{:?}",
        result.candidates()
    );
}

#[test]
fn rejects_collisions_after_normalization() {
    let command = Command::new("app")
        .enable_flag_normalization()
        .flag(Flag::new("output-dir", ValueParser::bool()))
        .flag(Flag::new("output_dir", ValueParser::bool()))
        .action(|_| Ok(()));

    let error = command.validate().unwrap_err();

    assert!(error.to_string().contains("normalization"), "{error}");
}

#[test]
fn constraints_accept_normalized_names() {
    let command = Command::new("app")
        .enable_flag_normalization()
        .flag(Flag::new("output-dir", ValueParser::string()))
        .flag(Flag::new("input-dir", ValueParser::string()))
        .required_together(["output_dir", "input_dir"])
        .action(|_| Ok(()));

    command
        .try_parse_from(["app", "--output_dir", "dist", "--input_dir", "src"])
        .unwrap();
}

#[test]
fn normalization_is_opt_in() {
    let command = Command::new("app")
        .flag(Flag::new("output-dir", ValueParser::string()))
        .action(|_| Ok(()));

    let error = command
        .try_parse_from(["app", "--output_dir", "dist"])
        .unwrap_err();

    assert!(error.to_string().contains("unknown flag"), "{error}");
}
