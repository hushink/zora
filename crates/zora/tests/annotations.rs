use zora::{Command, Flag, ValueParser};

#[test]
fn command_annotations_are_exposed() {
    let command = Command::new("app")
        .annotation("owner", "platform")
        .annotation("owner", "infra")
        .annotation("tier", "backend")
        .action(|_| Ok(()));

    assert_eq!(
        command.annotations().get("owner").map(String::as_str),
        Some("infra")
    );
    assert_eq!(
        command.annotations().get("tier").map(String::as_str),
        Some("backend")
    );
    command.validate().unwrap();
}

#[test]
fn flag_annotations_are_exposed() {
    let flag = Flag::new("token", ValueParser::string())
        .annotation("secret", "true")
        .annotation("owner", "auth");

    assert_eq!(
        flag.annotations().get("secret").map(String::as_str),
        Some("true")
    );
    assert_eq!(
        flag.annotations().get("owner").map(String::as_str),
        Some("auth")
    );
}
