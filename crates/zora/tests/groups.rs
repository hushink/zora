use zora::{Command, Group};

#[test]
fn renders_commands_under_group_headings() {
    let command = Command::new("app")
        .group(Group::new("core", "Core Commands"))
        .subcommand(
            Command::new("serve")
                .about("Start the server")
                .in_group("core")
                .action(|_| Ok(())),
        )
        .subcommand(
            Command::new("misc")
                .about("Miscellaneous")
                .action(|_| Ok(())),
        );

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(
        text.contains("Core Commands:\n  serve  Start the server"),
        "{text}"
    );
    assert!(text.contains("Additional Commands:"), "{text}");
    assert!(text.contains("misc"), "{text}");
    assert!(!text.contains("Available Commands:"), "{text}");
}

#[test]
fn sorts_groups_by_explicit_order() {
    let command = Command::new("app")
        .group(Group::new("second", "Second Commands").order(2))
        .group(Group::new("first", "First Commands").order(1))
        .subcommand(
            Command::new("beta")
                .about("Beta")
                .in_group("second")
                .action(|_| Ok(())),
        )
        .subcommand(
            Command::new("alpha")
                .about("Alpha")
                .in_group("first")
                .action(|_| Ok(())),
        );

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    let first = text.find("First Commands:").expect("first group");
    let second = text.find("Second Commands:").expect("second group");
    assert!(first < second, "{text}");
}

#[test]
fn ungrouped_commands_and_builtins_land_in_additional_commands() {
    let command = Command::new("app")
        .group(Group::new("core", "Core Commands"))
        .subcommand(
            Command::new("serve")
                .about("Start the server")
                .in_group("core")
                .action(|_| Ok(())),
        )
        .subcommand(Command::new("misc").about("Misc").action(|_| Ok(())));

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    let additional = text
        .find("Additional Commands:")
        .expect("additional section");
    let tail = &text[additional..];
    assert!(tail.contains("misc"), "{text}");
    assert!(tail.contains("help"), "{text}");
    assert!(tail.contains("completion"), "{text}");
}
