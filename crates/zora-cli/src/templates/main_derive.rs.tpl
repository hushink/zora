use zora_derive::{ZoraParser, ZoraSubcommand};

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(
    name = "__NAME__",
    about = "__ABOUT__",
    version = "0.1.0"
)]
struct App {
    #[zora(short = 'v', global, help = "Print verbose output")]
    verbose: bool,
    #[zora(subcommand)]
    commands: Commands,
}

#[derive(ZoraSubcommand)]
#[allow(dead_code)]
enum Commands {
    #[zora(about = "Print a greeting")]
    Hello {
        #[zora(help = "Name to greet", positional)]
        name: Option<String>,
    },
}

fn main() -> zora::ExitCode {
    App::command()
        .configure_subcommand("hello", |command| {
            command.action(|ctx| {
                let name = ctx
                    .matches
                    .get_positional("name")
                    .map(|value| value.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "world".to_owned());
                println!("Hello, {name}!");
                Ok(())
            })
        })
        // zora:add-commands
        .run()
}
