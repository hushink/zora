use zora::{Command, Flag, Group, ValueParser};

#[test]
fn renders_flag_groups_in_help() {
    let command = Command::new("app")
        .flag_group(Group::new("network", "Network").order(1))
        .flag_group(Group::new("output", "Output").order(0))
        .flag(
            Flag::new("host", ValueParser::string())
                .help_group("network")
                .help("Host"),
        )
        .flag(
            Flag::new("port", ValueParser::u16())
                .help_group("network")
                .help("Port"),
        )
        .flag(
            Flag::new("json", ValueParser::bool())
                .help_group("output")
                .help("JSON output"),
        )
        .flag(Flag::new("verbose", ValueParser::bool()).help("Verbose"));

    let mut help = Vec::new();
    command.render_help_to(&mut help).unwrap();
    let help = String::from_utf8(help).unwrap();

    let output = help.find("Output:").expect("Output heading");
    let network = help.find("Network:").expect("Network heading");
    assert!(output < network, "{help}");
    assert!(help.contains("--host"), "{help}");
    assert!(help.contains("--port"), "{help}");
    assert!(help.contains("--json"), "{help}");
    assert!(help.contains("--verbose"), "{help}");
}

#[test]
fn rejects_unknown_flag_group() {
    let error = Command::new("app")
        .flag(Flag::new("host", ValueParser::string()).help_group("missing"))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(error.to_string().contains("unknown flag group"), "{error}");
}

#[test]
fn rejects_duplicate_flag_groups() {
    let error = Command::new("app")
        .flag_group(Group::new("network", "Network"))
        .flag_group(Group::new("network", "Other Network"))
        .action(|_| Ok(()))
        .validate()
        .unwrap_err();

    assert!(
        error.to_string().contains("duplicate flag group"),
        "{error}"
    );
}
