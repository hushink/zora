use zora::{Command, Flag, ValueParser};
use zora_doc::{ManOptions, render_man, render_man_with_inherited, render_man_with_options};

#[test]
fn renders_custom_man_metadata() {
    let options = ManOptions::new()
        .section("8")
        .date("2026-12-05")
        .source("zora 0.2.0")
        .manual("System Administration");

    let page = render_man_with_options(&Command::new("app").about("Demo"), &options);

    assert!(
        page.starts_with(".TH APP 8 \"2026-12-05\" \"zora 0.2.0\" \"System Administration\"\n"),
        "{page}"
    );
}

#[test]
fn default_man_metadata_is_unchanged() {
    let page = render_man(&Command::new("app"));

    assert!(page.starts_with(".TH APP 1\n"), "{page}");
}

#[test]
fn escapes_quotes_in_man_metadata() {
    let options = ManOptions::new().source(r#"zora "quoted""#);

    let page = render_man_with_options(&Command::new("app"), &options);

    assert!(
        page.starts_with(".TH APP 1 \"\" \"zora \\\"quoted\\\"\" \"\"\n"),
        "{page}"
    );
}

fn demo() -> Command {
    Command::new("app")
        .about("Demo application")
        .long_about("A longer description.")
        .flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .subcommand(
            Command::new("serve")
                .about("Start the server")
                .action(|_| Ok(())),
        )
        .action(|_| Ok(()))
}

#[test]
fn renders_man_page_sections() {
    let text = render_man(&demo());

    assert!(text.contains(".TH APP 1"), "{text}");
    assert!(text.contains(".SH NAME"), "{text}");
    assert!(text.contains("app \\- Demo application"), "{text}");
    assert!(text.contains(".SH SYNOPSIS"), "{text}");
    assert!(text.contains(".SH DESCRIPTION"), "{text}");
    assert!(text.contains(".SH COMMANDS"), "{text}");
    assert!(text.contains(".SH OPTIONS"), "{text}");
    assert!(text.contains(".B \\-v, \\-\\-verbose"), "{text}");
    assert!(text.contains("Verbose output"), "{text}");
}

#[test]
fn renders_aliases_examples_and_deprecated_commands() {
    let command = Command::new("app")
        .alias("a")
        .alias("app-alias")
        .example("app serve\napp stop")
        .subcommand(
            Command::new("old")
                .about("Old command")
                .deprecated("use serve")
                .action(|_| Ok(())),
        )
        .action(|_| Ok(()));

    let text = render_man(&command);

    assert!(text.contains(".SH ALIASES"), "{text}");
    assert!(text.contains("a, app\\-alias"), "{text}");
    assert!(text.contains(".SH EXAMPLES"), "{text}");
    assert!(text.contains("app serve\napp stop"), "{text}");
    assert!(text.contains("Old command (deprecated)"), "{text}");
}

#[test]
fn escapes_roff_control_lines() {
    let command = Command::new("app")
        .about(".hidden macro")
        .flag(Flag::new("mode", ValueParser::string()).help("'quote\n.line"))
        .action(|_| Ok(()));

    let text = render_man(&command);

    assert!(text.contains("\\&.hidden macro"), "{text}");
    assert!(text.contains("\\&'quote"), "{text}");
    assert!(text.contains("\\&.line"), "{text}");
}

#[test]
fn omits_hidden_flags() {
    let command = Command::new("app")
        .flag(Flag::new("visible", ValueParser::bool()).help("Visible"))
        .flag(
            Flag::new("secret", ValueParser::bool())
                .hidden()
                .help("Secret"),
        )
        .action(|_| Ok(()));

    let text = render_man(&command);

    assert!(text.contains("\\-\\-visible"), "{text}");
    assert!(!text.contains("\\-\\-secret"), "{text}");
}

#[test]
fn renders_inherited_persistent_flags() {
    let inherited = Flag::new("verbose", ValueParser::bool())
        .short('v')
        .help("Verbose output");
    let command = Command::new("serve").action(|_| Ok(()));

    let text = render_man_with_inherited(&command, &[&inherited]);

    assert!(text.contains(".SH GLOBAL OPTIONS"), "{text}");
    assert!(text.contains(".B \\-v, \\-\\-verbose"), "{text}");
    assert!(text.contains("Verbose output"), "{text}");
}
