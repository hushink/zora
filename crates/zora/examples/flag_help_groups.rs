use zora::{Command, Flag, Group, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("app")
        .about("Flags grouped by purpose")
        .flag_group(Group::new("network", "Network").order(0))
        .flag_group(Group::new("output", "Output").order(1))
        .flag(
            Flag::new("host", ValueParser::string())
                .alias("hostname")
                .help_group("network")
                .help("Remote host"),
        )
        .flag(
            Flag::new("port", ValueParser::u16())
                .help_group("network")
                .default_value("8080")
                .help("Remote port"),
        )
        .flag(
            Flag::new("json", ValueParser::bool())
                .help_group("output")
                .help("Print JSON"),
        )
        .action(|ctx| {
            let host = ctx
                .matches
                .get_one::<String>("host")
                .cloned()
                .unwrap_or_else(|| "localhost".to_owned());
            let port = ctx.matches.get_one::<u16>("port").copied().unwrap_or(8080);
            println!("{host}:{port} json={}", ctx.matches.get_flag("json"));
            Ok(())
        })
        .run()
}
