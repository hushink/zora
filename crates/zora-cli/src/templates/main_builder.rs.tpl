use zora::{Command, Flag, Positional, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("__NAME__")
        .about("__ABOUT__")
        .version("0.1.0")
        .persistent_flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Print verbose output"),
        )
        .subcommand(
            Command::new("hello")
                .about("Print a greeting")
                .positional(Positional::new("name").optional())
                .action(|ctx| {
                    let name = ctx
                        .matches
                        .get_positional("name")
                        .map(|value| value.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "world".to_owned());
                    println!("Hello, {name}!");
                    Ok(())
                }),
        )
        // zora:add-commands
        .run()
}
