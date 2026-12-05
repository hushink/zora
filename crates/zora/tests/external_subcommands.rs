use zora::{Command, Flag, Parsed, ValueParser};

fn app() -> Command {
    Command::new("app")
        .allow_external_subcommands()
        .flag(Flag::new("verbose", ValueParser::bool()))
        .subcommand(Command::new("serve").action(|_| Ok(())))
        .action(|_| Ok(()))
}

fn invocation(command: &Command, args: &[&str]) -> zora::Invocation {
    match command.try_parse_from(args.iter().copied()).unwrap() {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

fn external(matches: &zora::Matches) -> Option<(&str, Vec<String>)> {
    matches.external_subcommand().map(|(name, args)| {
        (
            name,
            args.iter()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect(),
        )
    })
}

#[test]
fn captures_unknown_subcommands_and_raw_arguments() {
    let invocation = invocation(&app(), &["app", "plugin", "--foo", "bar"]);
    let matches = invocation.matches();

    assert_eq!(
        external(matches),
        Some(("plugin", vec!["--foo".to_owned(), "bar".to_owned()]))
    );
    assert!(!matches.get_flag("verbose"));
}

#[test]
fn parses_known_flags_before_external_subcommands() {
    let invocation = invocation(&app(), &["app", "--verbose", "plugin", "--foo"]);
    let matches = invocation.matches();

    assert!(matches.get_flag("verbose"));
    assert_eq!(
        external(matches),
        Some(("plugin", vec!["--foo".to_owned()]))
    );
}

#[test]
fn known_subcommands_still_win() {
    let invocation = invocation(&app(), &["app", "serve"]);

    assert_eq!(invocation.path(), ["app", "serve"]);
    assert_eq!(external(invocation.matches()), None);
}

#[test]
fn external_subcommands_are_opt_in() {
    let command = Command::new("app").subcommand(Command::new("serve").action(|_| Ok(())));

    let error = command.try_parse_from(["app", "plugin"]).unwrap_err();

    assert!(error.to_string().contains("unknown command"), "{error}");
}

#[test]
fn terminator_still_passes_remaining_arguments() {
    let invocation = invocation(&app(), &["app", "--", "plugin", "x"]);

    assert_eq!(
        external(invocation.matches()),
        Some(("plugin", vec!["x".to_owned()]))
    );
}
