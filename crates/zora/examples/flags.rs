use zora::{Command, Flag, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("deploy")
        .about("Deploy an application")
        .flag(
            Flag::new("verbose", ValueParser::count())
                .short('v')
                .help("Increase verbosity"),
        )
        .flag(
            Flag::new("target", ValueParser::string())
                .short('t')
                .default_value("staging")
                .possible_values(["staging", "production"])
                .help("Deployment target"),
        )
        .flag(Flag::new("dry-run", ValueParser::bool()).help("Do not apply changes"))
        .action(|ctx| {
            let target = ctx
                .matches
                .get_one::<String>("target")
                .map(String::as_str)
                .unwrap_or("staging");
            println!("target = {target}");
            println!("verbose = {}", ctx.matches.get_count("verbose"));
            println!("dry_run = {}", ctx.matches.get_flag("dry-run"));
            Ok(())
        })
        .run()
}
