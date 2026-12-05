mod common;

use common::SharedBuffer;
use zora::{Command, Parsed, Shell};

fn script(command: &Command, shell: Shell) -> String {
    let mut output = Vec::new();
    command
        .render_completion_script_to(shell, false, &mut output)
        .unwrap();
    String::from_utf8(output).unwrap()
}

#[test]
fn bash_script_handles_completion_directives() {
    let command = Command::new("app").action(|_| Ok(()));

    let script = script(&command, Shell::Bash);

    assert!(script.contains("compopt -o nospace"), "{script}");
    assert!(script.contains("compopt -o nosort"), "{script}");
    assert!(script.contains("compopt +o default"), "{script}");
    assert!(script.contains("compopt -o default"), "{script}");
    assert!(script.contains(":error"), "{script}");
}

#[test]
fn zsh_script_handles_completion_directives() {
    let command = Command::new("app").action(|_| Ok(()));

    let script = script(&command, Shell::Zsh);

    assert!(script.contains("-S ''"), "{script}");
    assert!(script.contains("-V "), "{script}");
    assert!(script.contains("-d descriptions"), "{script}");
    assert!(script.contains(":error"), "{script}");
}

#[test]
fn fish_and_powershell_scripts_report_errors_and_keep_descriptions() {
    let command = Command::new("app").action(|_| Ok(()));

    let fish = script(&command, Shell::Fish);
    assert!(fish.contains(":error"), "{fish}");
    assert!(fish.contains("printf '%s\\n' $line"), "{fish}");

    let powershell = script(&command, Shell::PowerShell);
    assert!(powershell.contains(":error "), "{powershell}");
    assert!(powershell.contains("Write-Error"), "{powershell}");
}

#[test]
fn renders_completion_scripts_for_all_shells() {
    let command = Command::new("app").action(|_| Ok(()));

    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::PowerShell] {
        let mut output = Vec::new();
        command
            .render_completion_script_to(shell, false, &mut output)
            .unwrap();
        let script = String::from_utf8(output).unwrap();

        assert!(script.contains("__complete"), "{shell:?}: {script}");
        assert!(script.contains("app"), "{shell:?}: {script}");
    }
}

#[test]
fn parses_completion_subcommand_shell() {
    let command = Command::new("app").action(|_| Ok(()));

    match command
        .try_parse_from(["app", "completion", "bash"])
        .unwrap()
    {
        Parsed::CompletionScript {
            shell,
            no_descriptions,
        } => {
            assert_eq!(shell, Shell::Bash);
            assert!(!no_descriptions);
        }
        other => panic!("expected completion script, got {other:?}"),
    }
}

#[test]
fn parses_no_descriptions_flag() {
    let command = Command::new("app").action(|_| Ok(()));

    match command
        .try_parse_from(["app", "completion", "zsh", "--no-descriptions"])
        .unwrap()
    {
        Parsed::CompletionScript {
            shell,
            no_descriptions,
        } => {
            assert_eq!(shell, Shell::Zsh);
            assert!(no_descriptions);
        }
        other => panic!("expected completion script, got {other:?}"),
    }
}

#[test]
fn completion_subcommand_requires_a_shell() {
    let command = Command::new("app").action(|_| Ok(()));

    let error = command.try_parse_from(["app", "completion"]).unwrap_err();

    assert!(
        error.to_string().contains("requires a shell name"),
        "{error}"
    );
}

#[test]
fn completion_subcommand_rejects_unknown_shell() {
    let command = Command::new("app").action(|_| Ok(()));

    let error = command
        .try_parse_from(["app", "completion", "tcsh"])
        .unwrap_err();

    assert!(
        error.to_string().contains("unsupported shell 'tcsh'"),
        "{error}"
    );
}

#[test]
fn run_with_io_writes_completion_script() {
    let command = Command::new("app").action(|_| Ok(()));

    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let code = command.run_with_io(["app", "completion", "bash"], out.clone(), err.clone());

    assert_eq!(code, zora::ExitCode::SUCCESS);
    assert!(out.contents().contains("__complete"));
    assert!(err.is_empty(), "{}", err.contents());
}

#[test]
fn scripts_handle_active_help() {
    let command = Command::new("app").action(|_| Ok(()));

    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::PowerShell] {
        let script = script(&command, shell);
        assert!(script.contains(":activehelp"), "{shell:?}: {script}");
    }
}

#[test]
fn no_descriptions_scripts_use_no_desc_protocol() {
    let command = Command::new("app").action(|_| Ok(()));

    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::PowerShell] {
        let mut output = Vec::new();
        command
            .render_completion_script_to(shell, true, &mut output)
            .unwrap();
        let script = String::from_utf8(output).unwrap();
        assert!(script.contains("__completeNoDesc"), "{shell:?}: {script}");
    }

    let mut output = Vec::new();
    command
        .render_completion_script_to(Shell::Bash, false, &mut output)
        .unwrap();
    let script = String::from_utf8(output).unwrap();
    assert!(script.contains(" __complete "), "{script}");
    assert!(!script.contains("__completeNoDesc"), "{script}");
}

#[test]
fn no_descriptions_flag_can_be_disabled() {
    let command = Command::new("app")
        .disable_no_desc_flag()
        .action(|_| Ok(()));

    let error = command
        .try_parse_from(["app", "completion", "bash", "--no-descriptions"])
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("unknown flag '--no-descriptions'"),
        "{error}"
    );

    let mut output = Vec::new();
    command.render_completion_help_to(&mut output).unwrap();
    let help = String::from_utf8(output).unwrap();
    assert!(!help.contains("--no-descriptions"), "{help}");
    assert!(help.contains("completion <shell>"), "{help}");
}

#[test]
fn completion_help_is_available() {
    let command = Command::new("app").action(|_| Ok(()));

    match command
        .try_parse_from(["app", "completion", "--help"])
        .unwrap()
    {
        Parsed::CompletionHelp => {}
        other => panic!("expected completion help, got {other:?}"),
    }

    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let code = command.run_with_io(["app", "completion", "--help"], out.clone(), err.clone());

    assert_eq!(code, zora::ExitCode::SUCCESS);
    assert!(
        out.contents().contains("completion <shell>"),
        "{:?}",
        err.contents()
    );
}

#[test]
fn user_defined_completion_command_wins() {
    let command = Command::new("app").subcommand(
        Command::new("completion")
            .about("Custom completion command")
            .action(|_| Ok(())),
    );

    match command.try_parse_from(["app", "completion"]).unwrap() {
        Parsed::Run(invocation) => assert_eq!(invocation.path(), ["app", "completion"]),
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}
