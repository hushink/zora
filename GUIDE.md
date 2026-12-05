# zora user guide

This guide is a task-oriented walkthrough of zora. For a shorter overview, see
[README.md](https://github.com/hushink/zora/blob/main/README.md). For API details, use `cargo doc --open -p zora`.

## Installation

```bash
cargo add zora
cargo add zora-derive   # optional, for derive macros
cargo add zora-doc      # optional, for generated documentation
```

zora requires Rust 1.95 or newer. The core has no third-party dependencies when
built with `--no-default-features`.

## A first command (builder)

```rust
use zora::{Command, Flag, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("greet")
        .about("Greet someone")
        .version("0.1.0")
        .flag(
            Flag::new("shout", ValueParser::bool())
                .short('s')
                .help("Upper-case the greeting"),
        )
        .positional(zora::Positional::new("name").optional())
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

`Command::run` parses `std::env::args_os()`, prints help/version when requested,
maps usage errors to exit code `2`, and runtime errors to `1`.

## A first command (derive)

```rust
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
    println!("added: {}", ctx.matches.get_positional("text").unwrap().to_string_lossy());
    Ok(())
}

fn list(_: &zora::Ctx<'_>) -> zora::Result<()> {
    println!("no notes yet");
    Ok(())
}

fn main() -> zora::ExitCode {
    App::command().run()
}
```

See `crates/zora-derive/examples/derive_app.rs` for the complete example.

## Flags

```rust
Flag::new("config", ValueParser::path())
    .short('c')
    .alias("configuration")          // long alias
    .value_name("FILE")
    .default_value("config.toml")
    .env("APP_CONFIG")
    .help("Configuration file")
    .help_group("config")            // heading declared with Command::flag_group
```

Useful flag options:

- `.multiple()` and `.value_delimiter(',')` for repeated or delimited values.
- `.possible_values(["auto", "never"])` for constrained values.
- `.required()` for required flags.
- `.default_missing_value("auto")` for optional values such as `--color[=WHEN]`.
- `.require_equals()` to require `--flag=<value>`; short flags use
  `-f=<value>`, and a default missing value may still be used alone.
- `.overrides_with("other")` for mutual last-one-wins behavior. Overrides
  accept long aliases, apply transitively within a group, and a flag that
  overrides a required flag satisfies that requirement when it is present.
- `.hide_default_value()`, `.hide_env()`, `.hide_possible_values()`, and
  `.hide_aliases()` for human-readable output.
- `.deprecated("use --new")` and `.hidden()` for lifecycle metadata.
- `.complete_values(|ctx| ...)` for dynamic completion.

Flag constraints:

```rust
Command::new("app")
    .flag(Flag::new("user", ValueParser::string()))
    .flag(Flag::new("password", ValueParser::string()))
    .required_together(["user", "password"])
    .mutually_exclusive(["json", "yaml"])
    .one_required(["token", "user"])
```

Constraint groups accept canonical flag names or long aliases and are checked
after defaults and environment fallbacks.

Call `.enable_flag_normalization()` on a command to treat `_` and `-` as
interchangeable in long flag names and aliases. Normalization applies to
parsing, constraint groups, override declarations, and completion; flag
declarations that would collide after normalization are rejected by
`validate()`.

## Positionals

```rust
Command::new("app")
    .positional(Positional::new("file").help("Input file"))
    .positional(
        Positional::new("rest")
            .num_args(0..)
            .allow_hyphen_values(),
    )
```

`allow_hyphen_values` accepts unknown `-`/`--` tokens as positional values;
known flags still parse. The `--` terminator always works.

## Command tree

```rust
Command::new("app")
    .subcommand(Command::new("serve").alias("s").action(|_| Ok(())))
    .subcommand(Command::new("status").hidden().action(|_| Ok(())))
    .default_subcommand("serve")
    .enable_prefix_matching()
    .enable_case_insensitive()
```

- `alias` and `default_subcommand` accept names or aliases.
- `enable_prefix_matching` accepts unique prefixes such as `sta` for `status`.
- `enable_case_insensitive` matches subcommand names and aliases without ASCII
  case.
- `group` and `in_group` render subcommands under headings.
- `allow_external_subcommands` captures an unknown subcommand name and all
  remaining raw arguments; read them with `Matches::external_subcommand()`.
  Known subcommands still win. Without it, an unknown subcommand is an error.
- `traverse_children` keeps the local flags of ancestor commands available
  after entering a subcommand. Persistent flags are inherited regardless of
  this setting.

## Help and errors

```rust
Command::new("app")
    .help_sections([
        zora::HelpSection::Usage,
        zora::HelpSection::Commands,
        zora::HelpSection::Flags,
    ])
    .help_renderer(MyHelpRenderer)
    .usage_renderer(MyUsageRenderer)
    .error_prefix("fatal:")
    .flag_error_handler(|_, error| error)
    .silence_usage()
    .silence_errors()
```

`Ctx::out`, `Ctx::err`, and `Ctx::input` route handler I/O through the
execution's injected streams. Use `run_with_io` or
`run_with_io_and_input` for tests.

## Async

Enable the `async` feature:

```toml
zora = { version = "0.2", features = ["async"] }
```

Then use `action_async`, `pre_run_async`, and the other async hook builders.
zora does not depend on a runtime; the caller drives the returned future.

## Shell completion

```rust
Command::new("app")
    .subcommand(
        Command::new("deploy")
            .flag(
                Flag::new("profile", ValueParser::string()).complete_values(|ctx| {
                    let candidates = ["dev", "staging", "prod"]
                        .into_iter()
                        .filter(|value| value.starts_with(ctx.partial()))
                        .map(zora::Candidate::new)
                        .collect();
                    zora::CompletionResult::new(candidates, zora::Directive::Default)
                        .with_active_help("Choose a deployment profile")
                }),
            )
            .action(|_| Ok(())),
    )
```

Generate scripts with the built-in `completion` command:

```bash
app completion bash > /etc/bash_completion.d/app
app completion zsh > "${fpath[1]}/_app"
app completion fish > ~/.config/fish/completions/app.fish
app completion powershell | Out-String | Invoke-Expression
```

`--no-descriptions` makes scripts call `__completeNoDesc`. Use
`hide_completion_command` or `disable_no_desc_flag` to customize the built-in
command.

## Documentation

`zora-doc` can write Markdown, reStructuredText, YAML, and man pages:

```rust
zora_doc::write_markdown_tree(&App::command(), "target/docs")?;
zora_doc::write_rest_tree(&App::command(), "target/rest")?;
zora_doc::write_yaml_tree(&App::command(), "target/yaml")?;
zora_doc::write_man_tree(&App::command(), "target/man")?;
```

Use the `_nested` variants when different parents can have same-named
subcommands. See `crates/zora-doc/examples/generate_docs.rs`.

## Scaffolding

```bash
cargo install zora-cli
zora new my-app
zora new my-app --builder
zora new my-app --ci
zora new my-app --license MIT --author "Ada Lovelace"
zora new my-app --dry-run
zora add deploy
zora add deploy:status
```

`--license` accepts `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`,
`ISC`, `Unlicense`, and `Zlib`, and generates the matching `LICENSE` file.
Unsupported SPDX identifiers are rejected. `zora add` inserts commands into the
generated `src/main.rs` at the `// zora:add-commands` marker, supports arbitrary
`parent:child:leaf` depths, rejects paths whose parent command does not exist,
and detects duplicates from both `Command::new` calls and
`#[derive(ZoraSubcommand)]` variants.

## Testing commands

```rust
use zora::{Command, Parsed};

let command = Command::new("app").action(|_| Ok(()));
match command.try_parse_from(["app", "--verbose"]).unwrap() {
    Parsed::Run(invocation) => {
        assert!(invocation.matches().get_flag("verbose"));
    }
    other => panic!("expected a runnable invocation, got {other:?}"),
}
```

`try_run_from` executes without I/O; `run_with_io` captures help, errors, and
handler output.

## Feature flags

| Feature | Default | Purpose |
|---|---|---|
| `color` | yes | ANSI colors and Unicode-aware help layout |
| `async` | no | Async handlers and hooks |

Build with `--no-default-features` for a dependency-free core.
