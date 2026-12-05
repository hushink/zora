use zora::{Command, Flag, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("app")
        .about("Flag aliases and a custom version line")
        .version("1.0.0")
        .version_template("{name} release {version}")
        .flag(
            Flag::new("color", ValueParser::string())
                .short('c')
                .alias("colour")
                .default_value("auto")
                .possible_values(["auto", "always", "never"])
                .help("Color mode"),
        )
        .action(|ctx| {
            let color = ctx
                .matches
                .get_one::<String>("color")
                .cloned()
                .unwrap_or_default();
            println!("color={color}");
            Ok(())
        })
        .run()
}
