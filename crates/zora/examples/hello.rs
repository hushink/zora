use zora::{Command, Positional};

fn main() -> zora::ExitCode {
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
        })
        .run()
}
