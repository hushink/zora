use zora::{Command, Flag, Positional, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("copy")
        .about("Copy a file")
        .version(env!("CARGO_PKG_VERSION"))
        .flag(
            Flag::new("config", ValueParser::path())
                .short('c')
                .value_name("FILE")
                .help("Configuration file"),
        )
        .flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .flag(Flag::new("internal-debug", ValueParser::bool()).hidden())
        .positional(Positional::new("source").help("File to copy"))
        .positional(
            Positional::new("destination")
                .optional()
                .help("Destination path"),
        )
        .action(|ctx| {
            let source = ctx
                .matches
                .get_positional("source")
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_default();
            let destination = ctx
                .matches
                .get_positional("destination")
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_else(|| format!("{source}.copy"));

            if ctx.matches.get_flag("verbose") {
                println!("copying {source} to {destination}");
            }
            println!("{source} -> {destination}");
            Ok(())
        })
        .run()
}
