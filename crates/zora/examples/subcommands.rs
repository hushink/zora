use zora::{Command, Flag, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("app")
        .about("Demo application")
        .persistent_flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .subcommand(
            Command::new("serve")
                .about("Start the server")
                .flag(
                    Flag::new("port", ValueParser::u16())
                        .default_value("8080")
                        .help("Port to listen on"),
                )
                .action(|ctx| {
                    let port = ctx.matches.get_one::<u16>("port").copied().unwrap_or(8080);
                    println!("serving on port {port}");
                    Ok(())
                }),
        )
        .subcommand(Command::new("status").about("Show status").action(|ctx| {
            println!("verbose = {}", ctx.matches.get_flag("verbose"));
            Ok(())
        }))
        .run()
}
