mod common;

use std::ffi::OsString;

use common::SharedBuffer;
use zora::{
    Candidate, Command, CompletionResult, Directive, Flag, Parsed, Positional, ValueParser,
};

fn complete(command: &Command, tokens: &[&str]) -> CompletionResult {
    command.complete_from(tokens.iter().map(|token| OsString::from(*token)))
}

fn values(result: &CompletionResult) -> Vec<&str> {
    result.candidates().iter().map(Candidate::value).collect()
}

#[test]
fn completes_subcommand_names() {
    let command = Command::new("app")
        .subcommand(Command::new("serve").about("Start").action(|_| Ok(())))
        .subcommand(Command::new("status").about("Status").action(|_| Ok(())));

    let result = complete(&command, &[""]);

    assert_eq!(values(&result), ["completion", "help", "serve", "status"]);
    assert_eq!(result.directive(), &Directive::Default);
}

#[test]
fn filters_candidates_by_partial_token() {
    let command = Command::new("app")
        .subcommand(Command::new("serve").action(|_| Ok(())))
        .subcommand(Command::new("status").action(|_| Ok(())));

    let result = complete(&command, &["sta"]);

    assert_eq!(values(&result), ["status"]);
}

#[test]
fn completes_long_flags() {
    let command = Command::new("app")
        .flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .action(|_| Ok(()));

    let result = complete(&command, &["--ver"]);

    assert_eq!(values(&result), ["--verbose"]);
    assert_eq!(result.candidates()[0].description(), Some("Verbose output"));
}

#[test]
fn completes_short_flags() {
    let command = Command::new("app")
        .flag(Flag::new("verbose", ValueParser::bool()).short('v'))
        .action(|_| Ok(()));

    let result = complete(&command, &["-"]);

    assert_eq!(values(&result), ["-v"]);
}

#[test]
fn does_not_complete_hidden_or_deprecated_flags() {
    let command = Command::new("app")
        .flag(Flag::new("visible", ValueParser::bool()).short('v'))
        .flag(Flag::new("secret", ValueParser::bool()).short('s').hidden())
        .flag(Flag::new("old", ValueParser::bool()).deprecated("use --visible"))
        .action(|_| Ok(()));

    assert_eq!(values(&complete(&command, &["--"])), ["--visible"]);
    assert_eq!(values(&complete(&command, &["-"])), ["-v"]);
}

#[test]
fn does_not_complete_hidden_or_deprecated_commands() {
    let command = Command::new("app")
        .subcommand(Command::new("secret").hidden().action(|_| Ok(())))
        .subcommand(
            Command::new("old")
                .deprecated("use serve")
                .action(|_| Ok(())),
        )
        .subcommand(Command::new("serve").action(|_| Ok(())));

    let result = complete(&command, &[""]);

    assert_eq!(values(&result), ["completion", "help", "serve"]);
}

#[test]
fn completes_builtin_completion_shells_and_flags() {
    let command = Command::new("app").action(|_| Ok(()));

    assert_eq!(
        values(&complete(&command, &["completion", ""])),
        ["bash", "zsh", "fish", "powershell"]
    );
    assert_eq!(values(&complete(&command, &["completion", "z"])), ["zsh"]);
    assert_eq!(
        values(&complete(&command, &["completion", "--"])),
        ["--help", "--no-descriptions"]
    );
    assert_eq!(values(&complete(&command, &["completion", "-"])), ["-h"]);
    assert!(values(&complete(&command, &["completion", "bash", ""])).is_empty());
}

#[test]
fn hidden_completion_command_is_not_suggested() {
    let command = Command::new("app")
        .hide_completion_command()
        .subcommand(Command::new("serve").action(|_| Ok(())));

    let result = complete(&command, &[""]);

    assert_eq!(values(&result), ["help", "serve"]);
}

#[test]
fn disabled_no_desc_flag_is_not_completed() {
    let command = Command::new("app")
        .disable_no_desc_flag()
        .action(|_| Ok(()));

    assert_eq!(
        values(&complete(&command, &["completion", "--"])),
        ["--help"]
    );
}

#[test]
fn completes_help_targets() {
    let command = Command::new("app")
        .subcommand(
            Command::new("serve")
                .subcommand(Command::new("start").action(|_| Ok(())))
                .action(|_| Ok(())),
        )
        .subcommand(Command::new("status").action(|_| Ok(())));

    assert_eq!(
        values(&complete(&command, &["help", ""])),
        ["serve", "status"]
    );
    assert_eq!(
        values(&complete(&command, &["help", "serve", ""])),
        ["start"]
    );
}

#[test]
fn disabled_flag_parsing_does_not_complete_flags() {
    let command = Command::new("app").subcommand(
        Command::new("exec")
            .disable_flag_parsing()
            .flag(Flag::new("verbose", ValueParser::bool()).short('v'))
            .positional(
                Positional::new("args")
                    .num_args(0..)
                    .possible_values(["one"]),
            ),
    );

    assert_eq!(values(&complete(&command, &["exec", "o"])), ["one"]);
    assert!(values(&complete(&command, &["exec", "--"])).is_empty());
    assert!(values(&complete(&command, &["exec", "-"])).is_empty());
}

#[test]
fn completes_explicit_values_for_optional_flags() {
    let command = Command::new("app")
        .flag(
            Flag::new("color", ValueParser::string())
                .short('c')
                .default_missing_value("auto")
                .possible_values(["auto", "never"]),
        )
        .action(|_| Ok(()));

    assert_eq!(
        values(&complete(&command, &["--color="])),
        ["auto", "never"]
    );
    assert_eq!(values(&complete(&command, &["--color=n"])), ["never"]);
    assert_eq!(values(&complete(&command, &["-c=n"])), ["never"]);
    assert!(values(&complete(&command, &["--color", ""])).is_empty());
}

#[test]
fn completes_short_flag_inline_values() {
    let command = Command::new("app")
        .flag(
            Flag::new("format", ValueParser::string())
                .short('f')
                .possible_values(["json", "yaml"]),
        )
        .flag(Flag::new("verbose", ValueParser::bool()).short('v'))
        .action(|_| Ok(()));

    assert_eq!(values(&complete(&command, &["-f=j"])), ["json"]);
    assert_eq!(values(&complete(&command, &["-fj"])), ["json"]);
    assert_eq!(values(&complete(&command, &["-f="])), ["json", "yaml"]);
    assert_eq!(values(&complete(&command, &["-vf=j"])), ["json"]);
}

#[test]
fn completes_nested_subcommands() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .subcommand(Command::new("start").action(|_| Ok(())))
            .action(|_| Ok(())),
    );

    let result = complete(&command, &["serve", "sta"]);

    assert_eq!(values(&result), ["start"]);
}

#[test]
fn skips_flag_values_when_resolving_command() {
    let command = Command::new("app")
        .flag(Flag::new("name", ValueParser::string()))
        .subcommand(Command::new("serve").action(|_| Ok(())));

    let result = complete(&command, &["--name", "x", "se"]);

    assert_eq!(values(&result), ["serve"]);
}

#[test]
fn completes_positional_possible_values() {
    let command = Command::new("app")
        .positional(Positional::new("format").possible_values(["json", "yaml"]))
        .action(|_| Ok(()));

    let result = complete(&command, &["j"]);

    assert_eq!(values(&result), ["json"]);
}

#[test]
fn renders_protocol_lines() {
    let result = CompletionResult::new(
        vec![
            Candidate::with_description("serve", "Start the server"),
            Candidate::new("status"),
        ],
        Directive::NoFileComp,
    );

    let mut output = Vec::new();
    result.render_to(&mut output).unwrap();

    assert_eq!(
        String::from_utf8(output).unwrap(),
        "serve\tStart the server\nstatus\n:nofilecomp\n"
    );
}

#[test]
fn renders_active_help_lines() {
    let result = CompletionResult::new(vec![Candidate::new("serve")], Directive::Default)
        .with_active_help("choose a command");

    let mut output = Vec::new();
    result.render_to(&mut output).unwrap();

    assert_eq!(
        String::from_utf8(output).unwrap(),
        "serve\n:activehelp choose a command\n:default\n"
    );
}

#[test]
fn no_desc_completion_omits_descriptions() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    match command
        .try_parse_from(["app", "__completeNoDesc", "se"])
        .unwrap()
    {
        Parsed::Complete(result) => {
            assert_eq!(values(&result), ["serve"]);
            assert_eq!(result.candidates()[0].description(), None);

            let mut output = Vec::new();
            result.render_to(&mut output).unwrap();
            assert_eq!(String::from_utf8(output).unwrap(), "serve\n:default\n");
        }
        other => panic!("expected completion, got {other:?}"),
    }
}

#[test]
fn double_underscore_complete_is_handled_by_parser() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    match command.try_parse_from(["app", "__complete", "se"]).unwrap() {
        Parsed::Complete(result) => assert_eq!(values(&result), ["serve"]),
        other => panic!("expected completion, got {other:?}"),
    }
}

#[test]
fn run_with_io_writes_completion_protocol() {
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let code = command.run_with_io(["app", "__complete", "se"], out.clone(), err.clone());

    assert_eq!(code, zora::ExitCode::SUCCESS);
    assert_eq!(out.contents(), "serve\tStart the server\n:default\n");
    assert!(err.is_empty(), "{}", err.contents());
}
