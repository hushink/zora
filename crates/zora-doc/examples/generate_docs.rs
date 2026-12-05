use std::path::Path;

use zora::{Command, Flag, ValueParser};

fn main() -> zora::ExitCode {
    let command = Command::new("demo")
        .about("Demo documentation generator")
        .version("1.0.0")
        .flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Print verbose output"),
        )
        .action(|_| Ok(()));

    let directory = Path::new("target/demo-docs");
    let result = zora_doc::write_markdown_tree(&command, directory)
        .and_then(|_| zora_doc::write_rest_tree(&command, directory.join("rest")))
        .and_then(|_| zora_doc::write_yaml_tree(&command, directory.join("yaml")))
        .and_then(|_| zora_doc::write_man_tree(&command, directory.join("man")));

    match result {
        Ok(_) => {
            println!("Wrote documentation to {}", directory.display());
            zora::ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("failed to write documentation: {error}");
            zora::ExitCode::FAILURE
        }
    }
}
