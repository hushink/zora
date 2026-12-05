use zora::{Command, Flag, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("app")
        .about("Mutually exclusive output flags")
        .flag(
            Flag::new("json", ValueParser::bool())
                .help("Print JSON")
                .overrides_with("yaml"),
        )
        .flag(
            Flag::new("yaml", ValueParser::bool())
                .help("Print YAML")
                .overrides_with("json"),
        )
        .action(|ctx| {
            println!(
                "json={} yaml={}",
                ctx.matches.get_flag("json"),
                ctx.matches.get_flag("yaml")
            );
            Ok(())
        })
        .run()
}
