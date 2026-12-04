use zora::{Command, Shell};

fn main() -> zora::ExitCode {
    let command = Command::new("demo").about("Completion demo").subcommand(
        Command::new("serve")
            .about("Start the server")
            .action(|_| Ok(())),
    );

    command
        .render_completion_script_to(Shell::Bash, false, &mut std::io::stdout())
        .expect("failed to render completion script");

    zora::ExitCode::SUCCESS
}
