use std::str::FromStr;

use zora::Parsed;
use zora_derive::{ZoraParser, ZoraSubcommand};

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

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app")]
struct PrimitiveValues {
    separator: char,
    big: u128,
    signed: i128,
}

#[test]
fn parses_char_and_128_bit_fields() {
    let command = PrimitiveValues::command().action(|_| Ok(()));
    let invocation = match command
        .try_parse_from([
            "app",
            "--separator",
            ",",
            "--big",
            "340282366920938463463374607431768211455",
            "--signed",
            "-170141183460469231731687303715884105728",
        ])
        .unwrap()
    {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    };

    assert_eq!(
        invocation.matches().get_one::<char>("separator").copied(),
        Some(',')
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

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app")]
struct CustomParser {
    #[zora(value_parser = "zora::ValueParser::from_str::<Mode>()")]
    mode: Mode,
    #[zora(value_parser = "zora::ValueParser::from_str::<Mode>()")]
    fallback: Option<Mode>,
}

#[test]
fn reads_custom_value_parsers() {
    let command = CustomParser::command().action(|_| Ok(()));
    let invocation = match command
        .try_parse_from(["app", "--mode", "fast", "--fallback", "slow"])
        .unwrap()
    {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    };

    assert_eq!(
        invocation.matches().get_one::<Mode>("mode"),
        Some(&Mode::Fast)
    );
    assert_eq!(
        invocation.matches().get_one::<Mode>("fallback"),
        Some(&Mode::Slow)
    );
}

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app", action = "App::run")]
struct App {
    #[zora(subcommand)]
    commands: Commands,
}

impl App {
    fn run(_ctx: &zora::Ctx<'_>) -> zora::Result<()> {
        println!("root action");
        Ok(())
    }
}

#[derive(ZoraSubcommand)]
#[allow(dead_code)]
enum Commands {
    #[zora(about = "Start the server", action = "serve_action")]
    Serve,
}

fn serve_action(_ctx: &zora::Ctx<'_>) -> zora::Result<()> {
    println!("serve action");
    Ok(())
}

#[test]
fn attaches_actions_from_attributes() {
    let command = App::command();
    command.validate().unwrap();

    let invocation = match command.try_parse_from(["app", "serve"]).unwrap() {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    };
    let _ = command.execute(invocation).unwrap();

    let invocation = match command.try_parse_from(["app"]).unwrap() {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    };
    let _ = command.execute(invocation).unwrap();
}

#[derive(ZoraParser)]
#[allow(dead_code)]
/// A documented command.
///
/// It has a longer description.
struct Documented {
    /// Verbose output
    verbose: bool,
}

#[test]
fn reads_doc_comments_as_metadata() {
    let command = Documented::command();

    assert_eq!(command.about_text(), Some("A documented command."));
    assert_eq!(
        command.long_about_text(),
        Some("A documented command.\nIt has a longer description.")
    );
    let verbose = command
        .flags()
        .find(|flag| flag.name() == "verbose")
        .expect("verbose flag");
    assert_eq!(verbose.help_text(), Some("Verbose output"));
}

#[derive(ZoraParser)]
#[allow(dead_code)]
/// Documentation that loses to an explicit attribute.
#[zora(about = "Explicit about")]
struct Explicit {
    verbose: bool,
}

#[test]
fn explicit_command_metadata_wins_over_docs() {
    let command = Explicit::command();
    assert_eq!(command.about_text(), Some("Explicit about"));
}

#[derive(ZoraParser)]
#[allow(dead_code)]
struct Skipped {
    /// Not exposed on the command line.
    #[zora(skip)]
    note: String,
    #[zora(short = 'v')]
    verbose: bool,
}

#[test]
fn skips_fields_marked_as_skipped() {
    let command = Skipped::command();
    let names: Vec<&str> = command.flags().map(|flag| flag.name()).collect();
    assert_eq!(names, ["verbose"]);
}

#[derive(ZoraParser)]
#[allow(dead_code)]
struct Values {
    #[zora(possible_values = "json,yaml")]
    format: String,
    #[zora(positional, possible_values = "fast,slow")]
    mode: Option<String>,
}

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app", before_help = "Before help", after_help = "After help")]
struct HelpText {}

#[test]
fn reads_help_text_attributes() {
    let command = HelpText::command();
    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(text.contains("Before help"), "{text}");
    assert!(text.contains("After help"), "{text}");
}

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app", default_subcommand = "serve")]
struct DefaultSubcommand {
    #[zora(subcommand)]
    commands: DefaultCommands,
}

#[derive(ZoraSubcommand)]
#[allow(dead_code)]
enum DefaultCommands {
    Serve,
}

#[test]
fn reads_default_subcommands() {
    let command = DefaultSubcommand::command()
        .configure_subcommand("serve", |command| command.action(|_| Ok(())));

    let invocation = match command.try_parse_from(["app"]).unwrap() {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    };

    assert_eq!(invocation.path(), ["app", "serve"]);
}

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app", allow_unknown_flags)]
struct AllowUnknownFlags {
    #[zora(short = 'v')]
    verbose: bool,
    #[zora(positional)]
    args: Vec<String>,
}

#[test]
fn reads_allow_unknown_flags() {
    let command = AllowUnknownFlags::command().action(|_| Ok(()));
    let invocation = match command.try_parse_from(["app", "--mystery", "-v"]).unwrap() {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    };

    assert!(invocation.matches().get_flag("verbose"));
    assert_eq!(invocation.matches().get_positional_many("args").len(), 1);
}

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "exec", disable_flag_parsing)]
struct Passthrough {
    #[zora(positional)]
    args: Vec<String>,
}

#[test]
fn reads_disable_flag_parsing() {
    let command = Passthrough::command().action(|_| Ok(()));
    let invocation = match command
        .try_parse_from(["exec", "--flag", "-x", "value"])
        .unwrap()
    {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    };

    assert_eq!(invocation.matches().get_positional_many("args").len(), 3);
}

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app")]
struct OptionalValue {
    #[zora(default_missing = "auto")]
    color: String,
}

#[test]
fn reads_default_missing_values() {
    let command = OptionalValue::command();
    let color = command
        .flags()
        .find(|flag| flag.name() == "color")
        .expect("color flag");

    assert_eq!(
        color
            .default_missing_value_raw()
            .map(|value| value.to_string_lossy().into_owned()),
        Some("auto".to_owned())
    );
}

#[derive(ZoraParser)]
#[allow(dead_code)]
struct ValueName {
    #[zora(value_name = "FILE")]
    config: String,
}

#[test]
fn reads_flag_value_names() {
    let command = ValueName::command();
    let config = command
        .flags()
        .find(|flag| flag.name() == "config")
        .expect("config flag");
    assert_eq!(config.value_name_text(), Some("FILE"));
}

#[derive(ZoraParser)]
#[allow(dead_code)]
struct HiddenFlag {
    #[zora(hidden)]
    secret: bool,
    visible: bool,
}

#[test]
fn hides_flagged_fields() {
    let command = HiddenFlag::command();
    let secret = command
        .flags()
        .find(|flag| flag.name() == "secret")
        .expect("secret flag");
    assert!(secret.is_hidden());
    let visible = command
        .flags()
        .find(|flag| flag.name() == "visible")
        .expect("visible flag");
    assert!(!visible.is_hidden());
}

#[derive(ZoraParser)]
#[allow(dead_code)]
struct PositionalHelp {
    /// Input file to read.
    #[zora(positional)]
    file: String,
}

#[test]
fn reads_positional_help_from_doc_comments() {
    let command = PositionalHelp::command();
    assert_eq!(
        command.positionals()[0].help_text(),
        Some("Input file to read.")
    );
}

#[test]
fn reads_possible_values() {
    let command = Values::command();

    let format = command
        .flags()
        .find(|flag| flag.name() == "format")
        .unwrap();
    assert_eq!(format.possible_value_list(), ["json", "yaml"]);

    assert_eq!(
        command.positionals()[0].possible_value_list(),
        ["fast", "slow"]
    );
}
