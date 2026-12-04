use zora::{Command, Parsed, Shell};

fn runnable(name: &str) -> Command {
    Command::new(name).action(|_| Ok(()))
}

#[test]
fn bin_name_is_used_in_help_usage() {
    let command = Command::new("app").bin_name("myapp").action(|_| Ok(()));

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(text.starts_with("Usage:\n  myapp"), "{text}");
}

#[test]
fn bin_name_is_used_for_subcommand_help_usage() {
    let command = Command::new("app").bin_name("myapp").subcommand(
        Command::new("serve")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    let mut output = Vec::new();
    command
        .render_help_for_path(&["app".to_owned(), "serve".to_owned()], &mut output)
        .unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(text.contains("Usage:\n  myapp serve"), "{text}");
}

#[test]
fn bin_name_is_used_for_version_output() {
    let command = Command::new("app").bin_name("myapp").version("1.2.3");

    let mut output = Vec::new();
    command.render_version_to(&mut output).unwrap();

    assert_eq!(String::from_utf8(output).unwrap(), "myapp 1.2.3\n");
}

#[test]
fn bin_name_is_used_in_completion_script() {
    let command = Command::new("app").bin_name("myapp").action(|_| Ok(()));

    let mut output = Vec::new();
    command
        .render_completion_script_to(Shell::Bash, false, &mut output)
        .unwrap();

    assert!(String::from_utf8(output).unwrap().contains("myapp"));
}

#[test]
fn suggestion_threshold_is_configurable() {
    let command = Command::new("app")
        .subcommand(
            Command::new("status")
                .about("Show status")
                .action(|_| Ok(())),
        )
        .suggestions_min_distance(0);

    let error = command.try_parse_from(["app", "stats"]).unwrap_err();

    assert!(!error.to_string().contains("did you mean"), "{error}");
}

#[test]
fn suggestions_can_be_disabled() {
    let command = Command::new("app")
        .subcommand(
            Command::new("status")
                .about("Show status")
                .action(|_| Ok(())),
        )
        .disable_suggestions();

    let error = command.try_parse_from(["app", "stats"]).unwrap_err();

    assert!(!error.to_string().contains("did you mean"), "{error}");
}

#[test]
fn prefix_matching_is_off_by_default() {
    let command = Command::new("app").subcommand(runnable("serve"));

    let error = command.try_parse_from(["app", "ser"]).unwrap_err();

    assert!(
        error.to_string().contains("unknown command 'ser'"),
        "{error}"
    );
}

#[test]
fn prefix_matching_can_be_enabled() {
    let command = Command::new("app")
        .enable_prefix_matching()
        .subcommand(runnable("serve"));

    match command.try_parse_from(["app", "ser"]).unwrap() {
        Parsed::Run(invocation) => assert_eq!(invocation.path(), ["app", "serve"]),
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn prefix_matching_reports_ambiguity() {
    let command = Command::new("app")
        .enable_prefix_matching()
        .subcommand(runnable("serve"))
        .subcommand(runnable("status"));

    let error = command.try_parse_from(["app", "s"]).unwrap_err();

    assert!(
        error.to_string().contains("ambiguous command 's'"),
        "{error}"
    );
}
