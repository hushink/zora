mod common;

use zora::Command;

#[test]
fn custom_error_prefix_is_used_for_usage_errors() {
    let command = Command::new("app")
        .error_prefix("fatal:")
        .action(|_| Ok(()));

    let (code, out, err) = common::run(&command, &["app", "--nope"]);

    assert_eq!(code.code(), 2);
    assert!(out.is_empty(), "{out}");
    assert!(err.starts_with("fatal: unknown flag"), "{err}");
}

#[test]
fn empty_error_prefix_omits_separator() {
    let command = Command::new("app").error_prefix("").action(|_| Ok(()));

    let (code, _out, err) = common::run(&command, &["app", "--nope"]);

    assert_eq!(code.code(), 2);
    assert!(err.starts_with("unknown flag"), "{err}");
}
