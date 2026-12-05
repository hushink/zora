use zora::{Command, Shell};

fn main() -> zora::ExitCode {
    let shell = std::env::args()
        .nth(1)
        .and_then(|name| Shell::from_name(&name))
        .unwrap_or(Shell::Bash);
    let command = Command::new("demo").about("Completion demo").subcommand(
        Command::new("serve")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    command
        .render_completion_script_to(shell, false, &mut std::io::stdout())
        .expect("failed to render completion script");

    zora::ExitCode::SUCCESS
}
