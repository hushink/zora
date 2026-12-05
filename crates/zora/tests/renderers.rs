mod common;

use std::io::{self, Write};

use common::SharedBuffer;
use zora::{Command, Flag, HelpRenderer, UsageRenderer};

struct MarkerHelp;

impl HelpRenderer for MarkerHelp {
    fn render(
        &self,
        command: &Command,
        usage_prefix: &str,
        _inherited: &[&Flag],
        writer: &mut dyn Write,
    ) -> io::Result<()> {
        writeln!(
            writer,
            "HELP renderer: {usage_prefix} -> {}",
            command.name()
        )
    }
}

struct MarkerUsage;

impl UsageRenderer for MarkerUsage {
    fn render_usage(
        &self,
        _command: &Command,
        path: Option<&[String]>,
        writer: &mut dyn Write,
    ) -> io::Result<()> {
        writeln!(
            writer,
            "USAGE renderer: {}",
            path.map(|path| path.join(" ")).unwrap_or_default()
        )
    }
}

#[test]
fn custom_help_renderer_is_used_for_help_flag() {
    let command = Command::new("app")
        .help_renderer(MarkerHelp)
        .action(|_| Ok(()));
    let out = SharedBuffer::default();
    let err = SharedBuffer::default();

    let code = command.run_with_io(["app", "--help"], out.clone(), err.clone());

    assert_eq!(code.code(), 0);
    assert_eq!(out.contents(), "HELP renderer: app -> app\n");
    assert!(err.is_empty(), "{}", err.contents());
}

#[test]
fn custom_help_renderer_is_used_for_help_subcommand() {
    let command = Command::new("app")
        .help_renderer(MarkerHelp)
        .subcommand(Command::new("serve").action(|_| Ok(())));
    let out = SharedBuffer::default();
    let err = SharedBuffer::default();

    let code = command.run_with_io(["app", "help", "serve"], out.clone(), err.clone());

    assert_eq!(code.code(), 0);
    assert_eq!(out.contents(), "HELP renderer: app serve -> serve\n");
    assert!(err.is_empty(), "{}", err.contents());
}

#[test]
fn custom_usage_renderer_is_used_for_usage_error() {
    let command = Command::new("app")
        .usage_renderer(MarkerUsage)
        .action(|_| Ok(()));
    let out = SharedBuffer::default();
    let err = SharedBuffer::default();

    let code = command.run_with_io(["app", "--nope"], out.clone(), err.clone());

    assert_eq!(code.code(), 2);
    assert!(out.is_empty(), "{}", out.contents());
    assert!(
        err.contents().contains("USAGE renderer: app"),
        "{}",
        err.contents()
    );
}
