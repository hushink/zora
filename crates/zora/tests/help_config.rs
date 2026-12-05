use zora::{Command, Flag, HelpSection, Positional, ValueParser};

fn runnable(name: &str) -> Command {
    Command::new(name).action(|_| Ok(()))
}

fn render(command: &Command) -> String {
    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    String::from_utf8(output).unwrap()
}

#[test]
fn renders_long_about_at_the_top() {
    let command = Command::new("app")
        .long_about("Detailed description")
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(text.starts_with("Detailed description\n\nUsage:"), "{text}");
}

#[test]
fn completion_command_can_be_hidden_from_help() {
    let command = Command::new("app")
        .hide_completion_command()
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(!text.contains("completion"), "{text}");
    assert!(matches!(
        command
            .try_parse_from(["app", "completion", "bash"])
            .unwrap(),
        zora::Parsed::CompletionScript { .. }
    ));
}

#[test]
fn renders_custom_flag_value_names() {
    let command = Command::new("app")
        .flag(
            Flag::new("config", ValueParser::string())
                .value_name("FILE")
                .help("Config file"),
        )
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(text.contains("--config <FILE>"), "{text}");
}

#[test]
fn hidden_flags_are_not_rendered() {
    let command = Command::new("app")
        .flag(Flag::new("visible", ValueParser::bool()).help("Visible"))
        .flag(
            Flag::new("secret", ValueParser::bool())
                .hidden()
                .help("Secret"),
        )
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(text.contains("--visible"), "{text}");
    assert!(!text.contains("--secret"), "{text}");
}

#[test]
fn renders_optional_flag_values() {
    let command = Command::new("app")
        .flag(
            Flag::new("color", ValueParser::string())
                .default_missing_value("auto")
                .help("Color mode"),
        )
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(text.contains("--color[=<color>]"), "{text}");
}

#[test]
fn renders_argument_descriptions_when_provided() {
    let command = Command::new("app")
        .positional(Positional::new("file").help("Input file"))
        .positional(Positional::new("output").optional().help("Output file"))
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(text.contains("Arguments:"), "{text}");
    assert!(text.contains("<file>"), "{text}");
    assert!(text.contains("Input file"), "{text}");
    assert!(text.contains("[output]"), "{text}");
    assert!(text.contains("Output file"), "{text}");
}

#[test]
fn renders_before_and_after_help_text() {
    let command = Command::new("app")
        .before_help("Before everything")
        .after_help("After everything")
        .flag(Flag::new("verbose", ValueParser::bool()))
        .action(|_| Ok(()));

    let text = render(&command);

    let before = text.find("Before everything").expect("before text");
    let usage = text.find("Usage:").expect("usage section");
    let flags = text.find("Flags:").expect("flags section");
    let after = text.find("After everything").expect("after text");
    assert!(before < usage, "{text}");
    assert!(flags < after, "{text}");
}

#[test]
fn renders_examples_section() {
    let command = Command::new("app")
        .example("app serve\napp status")
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(
        text.contains("Examples:\n  app serve\n  app status"),
        "{text}"
    );
}

#[test]
fn commands_can_keep_declaration_order() {
    let command = Command::new("app")
        .sort_commands(false)
        .subcommand(Command::new("zeta").about("Zeta").action(|_| Ok(())))
        .subcommand(Command::new("alpha").about("Alpha").action(|_| Ok(())));

    let text = render(&command);

    let zeta = text.find("zeta").expect("zeta");
    let alpha = text.find("alpha").expect("alpha");
    assert!(zeta < alpha, "{text}");
}

#[test]
fn flags_can_be_sorted_alphabetically() {
    let command = Command::new("app")
        .sort_flags(true)
        .flag(Flag::new("zeta", ValueParser::bool()))
        .flag(Flag::new("alpha", ValueParser::bool()))
        .action(|_| Ok(()));

    let text = render(&command);

    let alpha = text.find("--alpha").expect("alpha");
    let zeta = text.find("--zeta").expect("zeta");
    assert!(alpha < zeta, "{text}");
}

#[test]
fn help_sections_can_be_reordered() {
    let command = Command::new("app")
        .flag(Flag::new("verbose", ValueParser::bool()))
        .help_sections([HelpSection::Flags, HelpSection::Usage])
        .action(|_| Ok(()));

    let text = render(&command);

    let flags = text.find("Flags:").expect("flags");
    let usage = text.find("Usage:").expect("usage");
    assert!(flags < usage, "{text}");
}

#[test]
fn help_sections_can_be_disabled() {
    let command = Command::new("app")
        .flag(Flag::new("verbose", ValueParser::bool()))
        .help_sections([HelpSection::Usage])
        .action(|_| Ok(()));

    let text = render(&command);

    assert!(text.contains("Usage:"), "{text}");
    assert!(!text.contains("Flags:"), "{text}");
}

#[test]
fn help_flag_can_be_disabled() {
    let command = Command::new("app").disable_help_flag().action(|_| Ok(()));

    let error = command.try_parse_from(["app", "--help"]).unwrap_err();
    assert!(
        error.to_string().contains("unknown flag '--help'"),
        "{error}"
    );
    assert!(!render(&command).contains("--help"));
}

#[test]
fn help_command_can_be_disabled() {
    let command = Command::new("app")
        .disable_help_command()
        .subcommand(runnable("serve"));

    let error = command.try_parse_from(["app", "help"]).unwrap_err();
    assert!(
        error.to_string().contains("unknown command 'help'"),
        "{error}"
    );
    assert!(!render(&command).contains("Print this help message"));
}

#[test]
fn completion_command_can_be_disabled() {
    let command = Command::new("app")
        .disable_completion_command()
        .subcommand(runnable("serve"));

    let error = command
        .try_parse_from(["app", "completion", "bash"])
        .unwrap_err();
    assert!(
        error.to_string().contains("unknown command 'completion'"),
        "{error}"
    );
    assert!(!render(&command).contains("completion"));
}

#[test]
fn version_flag_is_rendered_and_can_be_disabled() {
    let command = Command::new("app").version("1.2.3").action(|_| Ok(()));

    let text = render(&command);
    assert!(text.contains("--version"), "{text}");

    let disabled = Command::new("app")
        .version("1.2.3")
        .disable_version_flag()
        .action(|_| Ok(()));
    assert!(!render(&disabled).contains("--version"));

    let error = disabled.try_parse_from(["app", "--version"]).unwrap_err();
    assert!(
        error.to_string().contains("unknown flag '--version'"),
        "{error}"
    );
}
