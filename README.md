# zora

A modern, cobra-inspired command-line framework for Rust.

[中文文档](README.zh-CN.md)

zora centers on a **runtime command tree**: build commands, attach flags and
positionals, and let zora handle parsing, help, errors, completion, and
lifecycle hooks. It is a ground-up Rust design, not a line-by-line port of
cobra.

## Highlights

- GNU/POSIX parsing: `--flag value`, `--flag=value`, `-fvalue`, `-f=value`,
  short-flag clusters, `--` terminator, interspersed positionals.
- Persistent flags inherited by subcommands, declarative positionals, typed
  values (`ValueParser`) with `get_one` / `get_many` / `try_get_*`.
- Lifecycle hooks: persistent pre-run (root → leaf), pre-run, action,
  post-run, persistent post-run (leaf → root).
- Automatic help with groups, aliases, examples, colors, Unicode-aware
  alignment, and terminal-width wrapping.
- Shell completion for bash, zsh, fish, and PowerShell, with dynamic callbacks.
- Did-you-mean suggestions, deprecated commands/flags, hidden commands,
  prefix matching, and command groups.
- Opt-in `async` handlers with no runtime dependency.
- Core has **zero third-party dependencies** when built with
  `--no-default-features`.

## Quick start

```toml
[dependencies]
zora = "0.1"
```

```rust
use zora::{Command, Flag, Positional, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("greet")
        .about("Greet someone")
        .flag(
            Flag::new("shout", ValueParser::bool())
                .short('s')
                .help("Shout the greeting"),
        )
        .positional(Positional::new("name").optional())
        .action(|ctx| {
            let name = ctx
                .matches
                .get_positional("name")
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_else(|| "world".to_owned());
            let greeting = format!("Hello, {name}!");
            if ctx.matches.get_flag("shout") {
                println!("{}", greeting.to_uppercase());
            } else {
                println!("{greeting}");
            }
            Ok(())
        })
        .run()
}
```

`run()` parses process arguments, prints help/version when requested, runs
hooks and the action, and returns an exit code (`0` success, `2` usage error,
`1` runtime error by default).

## Shell completion

```bash
greet completion bash > ~/.local/share/bash-completion/completions/greet
greet completion zsh > "${fpath[1]}/_greet"
greet completion fish > ~/.config/fish/completions/greet.fish
greet completion powershell | Out-String | Invoke-Expression
```

Dynamic candidates can be supplied per command, flag, or positional:

```rust
use zora::{Candidate, Command, CompletionResult};

Command::new("app").subcommand(
    Command::new("deploy")
        .flag(zora::Flag::new("profile", zora::ValueParser::string()).complete_values(|ctx| {
            let items = ["dev", "staging"]
                .into_iter()
                .filter(|profile| profile.starts_with(ctx.partial()))
                .map(Candidate::new)
                .collect();
            CompletionResult::from(items)
        }))
        .action(|_| Ok(())),
);
```

## Async handlers

Enable the `async` feature and use `*_async` registration plus an async runner:

```rust
use zora::{Command, boxed_future};

#[tokio::main]
async fn main() -> zora::ExitCode {
    Command::new("fetch")
        .action_async(|_ctx| boxed_future(async {
            println!("fetching");
            Ok(())
        }))
        .run_async()
        .await
}
```

zora does not depend on any async runtime; the caller drives the future.

## Feature flags

| Feature | Default | Purpose |
|---|---|---|
| `color` | yes | ANSI colors (`anstyle`) and Unicode width (`unicode-width`) |
| `async` | no | Async handlers and hooks |

Build with `--no-default-features` for a dependency-free core.

## Configuration

```rust
Command::new("app")
    .bin_name("my-app")              // display name in usage/version/completion
    .color_choice(zora::ColorChoice::Never)
    .term_width(100)                 // help layout width
    .sort_commands(false)            // keep declaration order
    .sort_flags(true)                // alphabetical flags
    .disable_help_flag()
    .disable_help_command()
    .disable_completion_command()
    .disable_version_flag()
    .enable_prefix_matching()
    .disable_suggestions()
    .action(|_| Ok(()));
```

## Status

The project is at `0.1.0` and follows TDD. The test suite covers parsing,
validation, help, completion, hooks, async execution, and configuration.

Planned next milestones: `zora-doc` (markdown/man generation),
`zora-derive` (derive macros), and `zora-cli` (project scaffolding).

## License

Apache-2.0. See [LICENSE](LICENSE).
