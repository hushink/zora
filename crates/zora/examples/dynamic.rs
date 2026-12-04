use zora::{Command, Flag, ValueParser};

fn register(command: &mut Command, name: &'static str) {
    command.add_subcommand(
        Command::new(name)
            .about(format!("Manage {name}"))
            .action(move |_| {
                println!("running {name}");
                Ok(())
            }),
    );
}

fn main() -> zora::ExitCode {
    let mut app = Command::new("dynamic")
        .about("Build the command tree at runtime")
        .action(|_| Ok(()));
    app.add_flag(Flag::new("verbose", ValueParser::bool()).short('v'));

    for name in ["serve", "status"] {
        register(&mut app, name);
    }

    let names: Vec<&str> = app.subcommands().iter().map(Command::name).collect();
    eprintln!("registered subcommands: {}", names.join(", "));

    app.run()
}
