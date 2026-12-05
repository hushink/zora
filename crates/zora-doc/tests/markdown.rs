use zora::{Command, Flag, Positional, ValueParser};
use zora_doc::{render_markdown, render_markdown_with_inherited};

#[test]
fn renders_env_var_annotations() {
    let command = Command::new("app")
        .flag(Flag::new("token", ValueParser::string()).env("ZORA_TEST_TOKEN_HELP"));

    let output = render_markdown(&command);

    assert!(output.contains("[env: ZORA_TEST_TOKEN_HELP]"), "{output}");
}

fn demo() -> Command {
    Command::new("app")
        .about("Demo application")
        .long_about("A longer description.")
        .version("1.2.3")
        .alias("a")
        .example("app serve")
        .flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .flag(
            Flag::new("config", ValueParser::string())
                .help("Config file")
                .default_value("config.toml"),
        )
        .positional(Positional::new("file").optional())
        .subcommand(
            Command::new("serve")
                .about("Start the server")
                .action(|_| Ok(())),
        )
        .subcommand(
            Command::new("secret")
                .about("Hidden command")
                .hidden()
                .action(|_| Ok(())),
        )
        .action(|_| Ok(()))
}

#[test]
fn renders_header_usage_and_metadata() {
    let text = render_markdown(&demo());

    assert!(text.contains("# app"), "{text}");
    assert!(text.contains("A longer description."), "{text}");
    assert!(text.contains("**Version:** 1.2.3"), "{text}");
    assert!(text.contains("**Aliases:** a"), "{text}");
    assert!(text.contains("## Usage"), "{text}");
    assert!(text.contains("```text"), "{text}");
    assert!(text.contains("app [flags] [file] <command>"), "{text}");
    assert!(text.contains("## Examples"), "{text}");
    assert!(text.contains("app serve"), "{text}");
}

#[test]
fn lists_visible_commands_with_links() {
    let text = render_markdown(&demo());

    assert!(text.contains("## Commands"), "{text}");
    assert!(
        text.contains("- [`serve`](serve.md) — Start the server"),
        "{text}"
    );
    assert!(!text.contains("secret"), "{text}");
}

#[test]
fn renders_flag_aliases() {
    let command =
        Command::new("app").flag(Flag::new("color", ValueParser::string()).alias("colour"));

    let text = render_markdown(&command);

    assert!(text.contains("[aliases: colour]"), "{text}");
}

#[test]
fn hides_flag_details_in_generated_docs() {
    let command = Command::new("app").flag(
        Flag::new("mode", ValueParser::string())
            .alias("colour")
            .default_value("auto")
            .env("APP_MODE")
            .possible_values(["auto", "never"])
            .hide_default_value()
            .hide_env()
            .hide_possible_values()
            .hide_aliases(),
    );

    let text = render_markdown(&command);

    assert!(!text.contains("[default:"), "{text}");
    assert!(!text.contains("[env:"), "{text}");
    assert!(!text.contains("[possible values:"), "{text}");
    assert!(!text.contains("[aliases:"), "{text}");
}

#[test]
fn renders_require_equals_flags() {
    let command = Command::new("app").flag(Flag::new("port", ValueParser::u16()).require_equals());

    let text = render_markdown(&command);

    assert!(text.contains("--port=<port>"), "{text}");
}

#[test]
fn renders_arguments_table() {
    let text = render_markdown(&demo());

    assert!(text.contains("## Arguments"), "{text}");
    assert!(text.contains("| `file` | no |"), "{text}");
}

#[test]
fn escapes_pipes_and_newlines_in_tables() {
    let command = Command::new("app")
        .flag(Flag::new("mode", ValueParser::string()).help("One | two\nThree"))
        .positional(Positional::new("input").help("left | right\nnext"))
        .action(|_| Ok(()));

    let text = render_markdown(&command);

    assert!(text.contains("One \\| two<br>Three"), "{text}");
    assert!(text.contains("left \\| right<br>next"), "{text}");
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

    let text = render_markdown(&command);

    assert!(text.contains("`--color[=<color>]`"), "{text}");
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

    let text = render_markdown(&command);

    assert!(text.contains("`--config <FILE>`"), "{text}");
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

    let text = render_markdown(&command);

    assert!(text.contains("--visible"), "{text}");
    assert!(!text.contains("--secret"), "{text}");
}

#[test]
fn renders_positional_help() {
    let command = Command::new("app")
        .positional(Positional::new("file").help("Input file"))
        .action(|_| Ok(()));

    let text = render_markdown(&command);

    assert!(text.contains("| `file` | yes | Input file |"), "{text}");
}

#[test]
fn renders_flags_table() {
    let text = render_markdown(&demo());

    assert!(text.contains("## Flags"), "{text}");
    assert!(text.contains("`-v, --verbose`"), "{text}");
    assert!(text.contains("Verbose output"), "{text}");
    assert!(text.contains("`--config <config>`"), "{text}");
    assert!(text.contains("[default: config.toml]"), "{text}");
}

#[test]
fn renders_inherited_persistent_flags() {
    let inherited = Flag::new("verbose", ValueParser::bool())
        .short('v')
        .help("Verbose output");
    let command = Command::new("serve")
        .flag(Flag::new("port", ValueParser::u32()).help("Port"))
        .action(|_| Ok(()));

    let text = render_markdown_with_inherited(&command, &[&inherited]);

    assert!(text.contains("## Flags"), "{text}");
    assert!(text.contains("`--port <port>`"), "{text}");
    assert!(text.contains("## Global Flags"), "{text}");
    assert!(text.contains("`-v, --verbose`"), "{text}");
    assert!(text.contains("Verbose output"), "{text}");
}

#[test]
fn omits_global_flags_without_inherited_flags() {
    let text = render_markdown_with_inherited(&demo(), &[]);

    assert!(!text.contains("## Global Flags"), "{text}");
}
