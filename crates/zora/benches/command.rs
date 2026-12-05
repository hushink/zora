use std::ffi::OsString;
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use zora::{Command, Flag, Positional, ValueParser};

fn demo() -> Command {
    Command::new("app")
        .about("Demo application")
        .flag(Flag::new("verbose", ValueParser::bool()).short('v'))
        .flag(Flag::new("config", ValueParser::string()).short('c'))
        .positional(Positional::new("file"))
        .subcommand(
            Command::new("serve")
                .flag(Flag::new("port", ValueParser::u16()).short('p'))
                .action(|_| Ok(())),
        )
        .action(|_| Ok(()))
}

fn benchmarks(criterion: &mut Criterion) {
    let command = demo();

    criterion.bench_function("parse flags and positionals", |bencher| {
        bencher.iter(|| {
            let parsed = command
                .try_parse_from(["app", "-v", "--config", "config.toml", "input.txt"])
                .unwrap();
            black_box(parsed);
        });
    });

    criterion.bench_function("parse subcommand", |bencher| {
        bencher.iter(|| {
            let parsed = command
                .try_parse_from(["app", "serve", "--port", "8080"])
                .unwrap();
            black_box(parsed);
        });
    });

    criterion.bench_function("render help", |bencher| {
        bencher.iter(|| {
            let mut output = Vec::with_capacity(1024);
            command.render_help_to(&mut output).unwrap();
            black_box(output);
        });
    });

    criterion.bench_function("complete subcommands", |bencher| {
        bencher.iter(|| {
            let result = command.complete_from([OsString::from("s")]);
            black_box(result);
        });
    });

    criterion.bench_function("complete flags", |bencher| {
        bencher.iter(|| {
            let result = command.complete_from([OsString::from("--")]);
            black_box(result);
        });
    });
}

criterion_group!(benches, benchmarks);
criterion_main!(benches);
