use std::ffi::OsStr;

use zora::{Command, Flag, Positional, ValueParser};

#[test]
fn exposes_command_metadata() {
    let command = Command::new("app")
        .about("Short description")
        .long_about("Long description")
        .version("1.2.3")
        .alias("a")
        .example("app run")
        .action(|_| Ok(()));

    assert_eq!(command.about_text(), Some("Short description"));
    assert_eq!(command.long_about_text(), Some("Long description"));
    assert_eq!(command.version_text(), Some("1.2.3"));
    assert_eq!(command.aliases(), ["a"]);
    assert_eq!(command.examples(), Some("app run"));
    assert!(!command.is_hidden());
    assert!(!command.is_deprecated());
    assert_eq!(command.usage(), "app [flags]");
}

#[test]
fn exposes_hidden_and_deprecated_flags() {
    let hidden = Command::new("secret").hidden().deprecated("old command");
    assert!(hidden.is_hidden());
    assert!(hidden.is_deprecated());
}

#[test]
fn exposes_flag_metadata() {
    let flag = Flag::new("config", ValueParser::string())
        .short('c')
        .help("Config file")
        .default_value("config.toml")
        .possible_values(["a", "b"])
        .multiple()
        .value_delimiter(',');

    assert_eq!(flag.name(), "config");
    assert_eq!(flag.short_char(), Some('c'));
    assert_eq!(flag.help_text(), Some("Config file"));
    assert!(!flag.is_required());
    assert_eq!(flag.default_value_raw(), Some(OsStr::new("config.toml")));
    assert_eq!(flag.possible_value_list(), ["a", "b"]);
    assert!(flag.takes_value());
    assert!(flag.is_multiple());
    assert_eq!(flag.delimiter(), Some(','));
    assert!(!flag.is_deprecated());
}

#[test]
fn exposes_required_and_deprecated_flag_metadata() {
    let flag = Flag::new("token", ValueParser::string())
        .required()
        .deprecated("use --auth");

    assert!(flag.is_required());
    assert!(flag.is_deprecated());
}

#[test]
fn exposes_usage_for_command_paths() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .flag(Flag::new("port", ValueParser::u32()))
            .action(|_| Ok(())),
    );

    assert_eq!(
        command.usage_for_path(&["app".to_owned(), "serve".to_owned()]),
        Some("app serve [flags]".to_owned())
    );
    assert_eq!(
        command.usage_for_path(&["app".to_owned(), "missing".to_owned()]),
        None
    );
}

#[test]
fn exposes_flag_value_names() {
    let flag = Flag::new("config", ValueParser::string()).value_name("FILE");
    assert_eq!(flag.value_name_text(), Some("FILE"));

    let default = Flag::new("config", ValueParser::string());
    assert_eq!(default.value_name_text(), None);
}

#[test]
fn exposes_default_missing_flag_values() {
    let flag = Flag::new("color", ValueParser::string()).default_missing_value("auto");
    assert_eq!(
        flag.default_missing_value_raw()
            .map(|value| value.to_string_lossy().into_owned()),
        Some("auto".to_owned())
    );
}

#[test]
fn exposes_hidden_flag_metadata() {
    let hidden = Flag::new("secret", ValueParser::bool()).hidden();
    assert!(hidden.is_hidden());

    let visible = Flag::new("verbose", ValueParser::bool());
    assert!(!visible.is_hidden());
}

#[test]
fn exposes_positional_help() {
    let positional = Positional::new("file").help("Input file");

    assert_eq!(positional.help_text(), Some("Input file"));
}

#[test]
fn exposes_persistent_flags_separately() {
    let command = Command::new("app")
        .flag(Flag::new("local", ValueParser::bool()))
        .persistent_flag(Flag::new("global", ValueParser::bool()));

    let names: Vec<&str> = command.persistent_flags().iter().map(Flag::name).collect();
    assert_eq!(names, ["global"]);
}

#[test]
fn exposes_positional_metadata() {
    let required = Positional::new("files")
        .num_args(1..=3)
        .possible_values(["a", "b"]);

    assert_eq!(required.name(), "files");
    assert!(required.is_required());
    assert_eq!(required.min_values(), 1);
    assert_eq!(required.max_values(), Some(3));
    assert_eq!(required.possible_value_list(), ["a", "b"]);

    let optional = Positional::new("target").optional();
    assert!(!optional.is_required());
}
