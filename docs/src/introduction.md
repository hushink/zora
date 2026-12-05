# Introduction

**zora** is a modern, [cobra](https://github.com/spf13/cobra)-inspired
command-line framework for Rust. It centers on a runtime command tree: build
commands, attach flags and positionals, and let zora handle parsing, help,
errors, completion, and lifecycle hooks.

The published book lives at <https://hushink.github.io/zora/>.

## Installation

```bash
cargo add zora
cargo add zora-derive   # optional, for derive macros
cargo add zora-doc      # optional, for generated documentation
```

zora requires Rust 1.95 or newer. The core has no third-party dependencies
when built with `--no-default-features`.

## A first command

```rust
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
```

`run()` parses process arguments, prints help/version when requested, runs
hooks and the action, and returns an exit code (`0` success, `2` usage error,
`1` runtime error by default).

## Crates

| Crate | Purpose |
|---|---|
| `zora` | Command tree, parsing, help, completion, execution |
| `zora-derive` | `ZoraParser` and `ZoraSubcommand` derive macros |
| `zora-doc` | Markdown, man page, YAML, and reStructuredText generation |
| `zora-cli` | Project scaffolding (`zora new`, `zora add`) |

## Where to go next

- [User guide](guide.md) - task-oriented walkthrough of the API.
- [用户指南](guide.zh-CN.md) - the same guide in Chinese.
- [Examples](examples.md) - runnable examples from the repository.
- [GitHub](https://github.com/hushink/zora) - source, issues, and releases.
- [API documentation](https://docs.rs/zora) - generated rustdoc.
