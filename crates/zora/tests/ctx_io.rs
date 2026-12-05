mod common;

use std::io::{Read, Write};

use common::SharedBuffer;
use zora::Command;

#[test]
fn ctx_exposes_the_executing_command() {
    let command = Command::new("app").subcommand(Command::new("serve").action(|ctx| {
        assert_eq!(ctx.command_name(), "serve");
        assert_eq!(ctx.path, ["app", "serve"]);
        Ok(())
    }));

    let (code, out, err) = common::run(&command, &["app", "serve"]);
    assert_eq!(code.code(), 0, "{err}");
    assert!(out.is_empty(), "{out}");
    assert!(err.is_empty(), "{err}");
}

#[test]
fn ctx_writes_to_injected_writers() {
    let command = Command::new("app").action(|ctx| {
        writeln!(ctx.out(), "out line").unwrap();
        writeln!(ctx.err(), "err line").unwrap();
        Ok(())
    });

    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let code = command.run_with_io(["app"], out.clone(), err.clone());

    assert_eq!(code.code(), 0);
    assert_eq!(out.contents(), "out line\n");
    assert_eq!(err.contents(), "err line\n");
}

#[test]
fn ctx_reads_injected_input() {
    let command = Command::new("app").action(|ctx| {
        let mut input = String::new();
        ctx.input().read_to_string(&mut input).unwrap();
        assert_eq!(input, "hello");
        Ok(())
    });

    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let code = command.run_with_io_and_input(
        ["app"],
        std::io::Cursor::new(b"hello".to_vec()),
        out.clone(),
        err.clone(),
    );

    assert_eq!(code.code(), 0, "{}", err.contents());
    assert!(out.is_empty(), "{}", out.contents());
    assert!(err.is_empty(), "{}", err.contents());
}

#[test]
fn run_with_io_leaves_input_empty() {
    let command = Command::new("app").action(|ctx| {
        let mut input = String::new();
        ctx.input().read_to_string(&mut input).unwrap();
        assert!(input.is_empty());
        Ok(())
    });

    let (code, out, err) = common::run(&command, &["app"]);
    assert_eq!(code.code(), 0);
    assert!(out.is_empty());
    assert!(err.is_empty());
}
