use std::sync::{Arc, Mutex};

use zora::{Command, ExitCode, Flag, Parsed, ValueParser};

fn run(command: &Command, args: &[&str]) -> (ExitCode, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = command.run_with_io(args.iter().copied(), &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn alias_resolves_to_canonical_command() {
    let command =
        Command::new("app").subcommand(Command::new("serve").alias("s").action(|_| Ok(())));

    match command.try_parse_from(["app", "s"]).unwrap() {
        Parsed::Run(invocation) => assert_eq!(invocation.path(), ["app", "serve"]),
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn help_renders_aliases_section() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .alias("s")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    let mut output = Vec::new();
    command
        .render_help_for_path(&["app".to_owned(), "serve".to_owned()], &mut output)
        .unwrap();

    let text = String::from_utf8(output).unwrap();
    assert!(text.contains("Aliases:\n  serve, s"), "{text}");
}

#[test]
fn hidden_command_is_not_listed_in_help() {
    let command = Command::new("app")
        .subcommand(
            Command::new("secret")
                .hidden()
                .about("Secret command")
                .action(|_| Ok(())),
        )
        .subcommand(
            Command::new("serve")
                .about("Start the server")
                .action(|_| Ok(())),
        );

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(!text.contains("secret"), "{text}");
    assert!(text.contains("serve"), "{text}");
}

#[test]
fn deprecated_command_is_not_listed_in_help() {
    let command = Command::new("app").subcommand(
        Command::new("old")
            .deprecated("use serve instead")
            .about("Old command")
            .action(|_| Ok(())),
    );

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(!text.contains("old"), "{text}");
}

#[test]
fn deprecated_command_warns_but_runs() {
    let ran = Arc::new(Mutex::new(false));
    let flag = Arc::clone(&ran);
    let command =
        Command::new("app").subcommand(Command::new("old").deprecated("use serve instead").action(
            move |_| {
                *flag.lock().unwrap() = true;
                Ok(())
            },
        ));

    let (code, out, err) = run(&command, &["app", "old"]);

    assert_eq!(code, ExitCode::SUCCESS);
    assert!(out.is_empty(), "{out}");
    assert_eq!(
        err,
        "warning: command 'old' is deprecated: use serve instead\n"
    );
    assert!(*ran.lock().unwrap());
}

#[test]
fn deprecated_flag_warns_but_runs() {
    let ran = Arc::new(Mutex::new(false));
    let flag = Arc::clone(&ran);
    let command = Command::new("app")
        .flag(Flag::new("old", ValueParser::bool()).deprecated("use --new instead"))
        .action(move |_| {
            *flag.lock().unwrap() = true;
            Ok(())
        });

    let (code, out, err) = run(&command, &["app", "--old"]);

    assert_eq!(code, ExitCode::SUCCESS);
    assert!(out.is_empty(), "{out}");
    assert_eq!(
        err,
        "warning: flag '--old' is deprecated: use --new instead\n"
    );
    assert!(*ran.lock().unwrap());
}

#[test]
fn deprecated_flag_is_hidden_from_help() {
    let command = Command::new("app")
        .flag(
            Flag::new("old", ValueParser::bool())
                .deprecated("use --new instead")
                .help("Old flag"),
        )
        .action(|_| Ok(()));

    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let text = String::from_utf8(output).unwrap();

    assert!(!text.contains("--old"), "{text}");
}

#[test]
fn unknown_command_suggests_close_command() {
    let command = Command::new("app").subcommand(
        Command::new("status")
            .about("Show status")
            .action(|_| Ok(())),
    );

    let error = command.try_parse_from(["app", "stats"]).unwrap_err();

    assert!(
        error.to_string().contains("tip: did you mean 'status'?"),
        "{error}"
    );
}

#[test]
fn unknown_flag_suggests_close_flag() {
    let command = Command::new("app")
        .flag(Flag::new("verbose", ValueParser::bool()))
        .action(|_| Ok(()));

    let error = command.try_parse_from(["app", "--verbos"]).unwrap_err();

    assert!(
        error.to_string().contains("tip: did you mean '--verbose'?"),
        "{error}"
    );
}

#[test]
fn suggest_for_provides_explicit_suggestion() {
    let command = Command::new("app").subcommand(
        Command::new("start")
            .suggest_for("status")
            .action(|_| Ok(())),
    );

    let error = command.try_parse_from(["app", "status"]).unwrap_err();

    assert!(
        error.to_string().contains("tip: did you mean 'start'?"),
        "{error}"
    );
}
