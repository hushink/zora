use zora::{Command, Flag, ValueParser};
use zora_doc::render_man;

fn demo() -> Command {
    Command::new("app")
        .about("Demo application")
        .long_about("A longer description.")
        .flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .subcommand(
            Command::new("serve")
                .about("Start the server")
                .action(|_| Ok(())),
        )
        .action(|_| Ok(()))
}

#[test]
fn renders_man_page_sections() {
    let text = render_man(&demo());

    assert!(text.contains(".TH APP 1"), "{text}");
    assert!(text.contains(".SH NAME"), "{text}");
    assert!(text.contains("app \\- Demo application"), "{text}");
    assert!(text.contains(".SH SYNOPSIS"), "{text}");
    assert!(text.contains(".SH DESCRIPTION"), "{text}");
    assert!(text.contains(".SH COMMANDS"), "{text}");
    assert!(text.contains(".SH OPTIONS"), "{text}");
    assert!(text.contains(".B \\-v, \\-\\-verbose"), "{text}");
    assert!(text.contains("Verbose output"), "{text}");
}
