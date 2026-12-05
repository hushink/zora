use zora::{Command, Flag, ValueParser};

fn detailed() -> Command {
    Command::new("app")
        .flag(
            Flag::new("mode", ValueParser::string())
                .alias("colour")
                .default_value("auto")
                .env("APP_MODE")
                .possible_values(["auto", "never"])
                .help("Mode"),
        )
        .action(|_| Ok(()))
}

fn render(command: &Command) -> String {
    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    String::from_utf8(output).unwrap()
}

#[test]
fn displays_flag_details_by_default() {
    let text = render(&detailed());

    assert!(text.contains("[default: auto]"), "{text}");
    assert!(text.contains("[env: APP_MODE]"), "{text}");
    assert!(text.contains("[possible values: auto, never]"), "{text}");
    assert!(text.contains("[aliases: colour]"), "{text}");
}

#[test]
fn hides_default_values() {
    let command = Command::new("app")
        .flag(
            Flag::new("mode", ValueParser::string())
                .default_value("auto")
                .env("APP_MODE")
                .hide_default_value(),
        )
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(!text.contains("[default:"), "{text}");
    assert!(text.contains("[env: APP_MODE]"), "{text}");
}

#[test]
fn hides_environment_variables() {
    let command = Command::new("app")
        .flag(
            Flag::new("mode", ValueParser::string())
                .default_value("auto")
                .env("APP_MODE")
                .hide_env(),
        )
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(!text.contains("[env:"), "{text}");
    assert!(text.contains("[default: auto]"), "{text}");
}

#[test]
fn hides_possible_values() {
    let command = Command::new("app")
        .flag(
            Flag::new("mode", ValueParser::string())
                .possible_values(["auto", "never"])
                .hide_possible_values(),
        )
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(!text.contains("[possible values:"), "{text}");
}

#[test]
fn hides_aliases() {
    let command = Command::new("app")
        .flag(
            Flag::new("mode", ValueParser::string())
                .alias("colour")
                .hide_aliases(),
        )
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(!text.contains("[aliases:"), "{text}");

    match command.try_parse_from(["app", "--colour", "auto"]).unwrap() {
        zora::Parsed::Run(invocation) => {
            assert_eq!(
                invocation.matches().get_one::<String>("mode"),
                Some(&"auto".to_owned())
            );
        }
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}
