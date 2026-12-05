use zora_derive::{ZoraParser, ZoraSubcommand};

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "notes", about = "Manage notes", version = "0.1.0")]
struct App {
    #[zora(subcommand)]
    commands: Commands,
}

#[derive(ZoraSubcommand)]
#[allow(dead_code)]
enum Commands {
    #[zora(about = "Add a note", action = "add")]
    Add {
        #[zora(positional, help = "Note text")]
        text: String,
    },
    #[zora(about = "List notes", action = "list")]
    List,
}

fn add(ctx: &zora::Ctx<'_>) -> zora::Result<()> {
    let text = ctx
        .matches
        .get_positional("text")
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_default();
    println!("added: {text}");
    Ok(())
}

fn list(_ctx: &zora::Ctx<'_>) -> zora::Result<()> {
    println!("no notes yet");
    Ok(())
}

fn main() -> zora::ExitCode {
    App::command().run()
}
