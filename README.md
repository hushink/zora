# zora

[![CI](https://github.com/hushink/zora/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/hushink/zora/actions/workflows/ci.yml)
[![Release](https://github.com/hushink/zora/actions/workflows/release.yml/badge.svg?branch=main)](https://github.com/hushink/zora/actions/workflows/release.yml)

A modern, cobra-inspired command-line framework for Rust.

[Book](https://hushink.github.io/zora/) · [User guide](GUIDE.md) ·
[中文文档](README.zh-CN.md) · [中文用户指南](GUIDE.zh-CN.md)

zora centers on a **runtime command tree**: build commands, attach flags and
positionals, and let zora handle parsing, help, errors, completion, and
lifecycle hooks. It is a ground-up Rust design, not a line-by-line port of
cobra.

## Highlights

- GNU/POSIX parsing: `--flag value`, `--flag=value`, `-fvalue`, `-f=value`,
  short-flag clusters, `--` terminator, interspersed positionals,
  optional-value flags such as `--color[=WHEN]`, require-equals values, and
  hyphen-prefixed positional values. Opt-in flag name normalization treats
  `_` and `-` alike.
- External subcommand passthrough appears in `Matches`, and
  TraverseChildren-style parsing keeps ancestor local flags available after
  descending into a subcommand.
- Persistent flags inherited by subcommands, declarative positionals, typed
  values (`ValueParser`) with `get_one` / `get_many` / `try_get_*`, including
  durations, IP/socket addresses, and NonZero integers.
- Lifecycle hooks: persistent pre-run (root → leaf), pre-run, action,
  post-run, persistent post-run (leaf → root).
- Automatic help with groups, aliases, examples, colors, Unicode-aware
  alignment, and terminal-width wrapping that handles CJK text.
- Shell completion for bash, zsh, fish, and PowerShell, with dynamic callbacks.
- Did-you-mean suggestions, deprecated commands/flags, hidden commands/flags,
  long flag aliases, custom flag value placeholders, environment-variable
  fallbacks, unknown-flag passthrough, prefix matching, command groups, and
  command/flag annotations.
- Opt-in `async` handlers with no runtime dependency.
- Companion crates: `zora-derive` for derives, `zora-doc` for Markdown, man
  page, YAML, and reStructuredText generation, and `zora-cli` for project
  scaffolding.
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
        .positional(Positional::new("name").optional().help("Name to greet"))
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

## I/O injection

`Ctx` gives actions access to the executing command name and injectable
standard streams:

```rust
use std::io::Write;

Command::new("greet")
    .action(|ctx| {
        writeln!(ctx.out(), "hello from {}", ctx.command_name()).unwrap();
        Ok(())
    })
    .run();
```

`run_with_io(args, out, err)` and
`run_with_io_and_input(args, input, out, err)` route help, errors, and `Ctx`
output through owned readers/writers. The writers/readers are owned by the
execution; use a shared buffer if you need to inspect output afterwards. The
async equivalents are `run_async_with_io` and
`run_async_with_io_and_input`.

## Scaffolding

The `zora-cli` crate provides a `zora` binary that creates a new project with
an embedded template.

```bash
cargo install zora-cli
zora new my-app
zora new my-app --builder
zora new my-app --git
zora new my-app --path ./services
zora new my-app --description "Deploy helper" --author "Ada" --license MIT
zora new my-app --ci
zora new my-app --dry-run
zora add deploy
zora add deploy --about "Deploy application"
```

The default template uses `zora-derive`; `--builder` generates a builder-style
example instead. `--description`, `--author`, and `--license` are written to
`Cargo.toml`, and the description also becomes the application's about text.
`--license` accepts `MIT`, `Apache-2.0`, `BSD-2-Clause`, `BSD-3-Clause`,
`ISC`, `Unlicense`, and `Zlib`, and generates the matching `LICENSE` file.
`--ci` adds a GitHub Actions workflow at `.github/workflows/ci.yml`.
`--dry-run` prints the file plan without creating anything. Generated projects
depend on the current zora release line.

Run `zora add <name>` inside a generated project to append a subcommand.
`zora add parent:child:leaf` adds commands under existing parents at arbitrary
depth, rejects paths whose parent command does not exist, and detects duplicate
commands declared with `Command::new` or `#[derive(ZoraSubcommand)]`. Commands
are inserted before `.run()` after the `// zora:add-commands` marker in
`src/main.rs`.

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

Callbacks can inspect best-effort flag state parsed before the partial token
with `ctx.flag_value`, `ctx.flag_values`, and `ctx.flag_present`. Static
possible values are completed for a pending flag and after `--flag=` or a short
inline value such as `-f=value`. Completion also includes the synthesized
`help` and `completion` commands, their targets, and the supported shells. The
generated scripts apply `Directive` values where the target shell supports
them.

Callbacks can attach hints for the shell with
`CompletionResult::with_active_help("pick a profile")`. Active help is emitted
as `:activehelp` protocol lines after candidates, and the generated scripts
display it in the shell's message area. Generating a script with
`--no-descriptions` makes it call the `__completeNoDesc` protocol command, so
the application omits candidate descriptions.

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

## Derive macros

`zora-derive` provides two derives:

- `ZoraParser` builds a command from a struct and its named fields.
- `ZoraSubcommand` attaches each enum variant as a subcommand.

Fields become flags by default; `#[zora(positional)]` makes a positional,
`#[zora(subcommand)]` attaches a nested enum, and `#[zora(flatten)]` merges
another `ZoraParser` struct. Doc comments become command `about`/`long_about`
text and flag or positional help unless an explicit attribute overrides them.

### Command attributes

Apply these to a `ZoraParser` struct or a `ZoraSubcommand` variant.

| Attribute | Effect |
|---|---|
| `name = "..."` | Overrides the command name (defaults to kebab-case). |
| `about`, `long_about`, `before_help`, `after_help` | Set the corresponding help text sections. |
| `version = "..."`, `version_template = "..."` | Set the version and the `--version` template (`{name}`, `{version}`). |
| `bin_name = "..."` | Overrides the displayed binary name. |
| `alias = "..."` | Adds a command alias; repeatable. |
| `default_subcommand = "..."` | Runs this subcommand when none is provided. |
| `hidden` | Hides the command from help. |
| `deprecated = "..."` | Marks the command deprecated with a message. |
| `disable_flag_parsing` | Treats every argument as a positional. |
| `allow_unknown_flags` | Collects unknown flags as positional arguments. |
| `ignore_unknown_flags` | Drops unknown flags. |
| `normalize_flag_names` | Treats `_` and `-` as equivalent in long flag names. |
| `allow_external_subcommands` | Captures unknown subcommands with their raw arguments. |
| `traverse_children` | Keeps ancestor local flags available in subcommands. |
| `error_prefix = "..."` | Prefixes errors reported by this command. |
| `annotation = "key=value"` | Attaches metadata; repeatable. |
| `action = "path"` | Binds a synchronous action. |
| `action_async = "path"` | Binds an async action; requires the `async` feature. |
| `persistent_pre_run_async`, `pre_run_async`, `post_run_async`, `persistent_post_run_async` | Bind async lifecycle hooks; require the `async` feature. |

### Field attributes

Apply these to named fields of a `ZoraParser` struct or a `ZoraSubcommand`
variant.

| Attribute | Applies to | Effect |
|---|---|---|
| `name = "..."` | Flag, positional | Overrides the generated name. |
| `short = 'x'` | Flag | Adds a short flag. |
| `alias = "..."` | Flag | Adds a long flag alias; repeatable. |
| `value_name = "..."` | Flag | Sets the value placeholder. |
| `help = "..."` | Flag, positional | Sets help text. |
| `positional` | Field | Makes the field a positional instead of a flag. |
| `global` | Flag | Declares a persistent flag inherited by subcommands. |
| `required` | Flag, positional | Marks the value as required. |
| `require_equals` | Flag | Requires `--flag=<value>` (or `-f=<value>` for short flags). |
| `allow_hyphen_values` | Positional | Accepts `-`/`--` prefixed values. |
| `default = "..."` | Flag | Sets the default value. |
| `default_missing = "..."` | Flag | Sets the fallback for an optional value. |
| `env = "..."` | Flag | Adds an environment-variable fallback. |
| `value_delimiter = ','` | Flag | Splits delimited values. |
| `value_parser = "expr"` | Flag | Supplies a parser for types without a built-in one. |
| `possible_values = "a,b"` | Flag, positional | Constrains accepted values. |
| `overrides_with = "..."` | Flag | Last-one-wins with the named flags; accepts a comma-separated list. |
| `hidden` | Flag | Hides the flag from help. |
| `deprecated = "..."` | Flag | Marks the flag deprecated with a message. |
| `help_group = "..."` | Flag | Places the flag in a group declared with `Command::flag_group`. |
| `hide_default_value`, `hide_env`, `hide_possible_values`, `hide_aliases` | Flag | Hides the corresponding detail from human-readable help and docs. |
| `annotation = "key=value"` | Flag | Attaches metadata; repeatable. |
| `subcommand` | Field | Attaches a `ZoraSubcommand` enum; `Option`, `Vec`, and plain types are supported. |
| `flatten` | Field | Merges another `ZoraParser` struct; cannot be combined with other field attributes. |
| `skip` | Field | Excludes the field from the command tree. |

```rust
use zora_derive::{ZoraParser, ZoraSubcommand};

#[derive(ZoraParser)]
#[zora(name = "app", about = "Demo application")]
struct App {
    #[zora(short = 'v', help = "Verbose output")]
    verbose: bool,
    #[zora(subcommand)]
    commands: Commands,
}

#[derive(ZoraSubcommand)]
enum Commands {
    /// Start the server
    #[zora(action = "serve")]
    Serve {
        #[zora(short = 'p', help = "Port", default = "8080")]
        port: u16,
    },
}

fn serve(ctx: &zora::Ctx<'_>) -> zora::Result<()> {
    let port = ctx.matches.get_one::<u16>("port").copied().unwrap_or(8080);
    println!("serving on port {port}");
    Ok(())
}

fn main() -> zora::ExitCode {
    App::command().run()
}
```

## Documentation generation

`zora-doc` renders Markdown, roff man pages, YAML descriptions, and
reStructuredText, and writes a tree for every visible command. Subcommand pages
list persistent flags inherited from their ancestors.

```rust
zora_doc::write_markdown_tree(&App::command(), "target/docs")?;
zora_doc::write_man_tree(&App::command(), "target/man")?;
zora_doc::write_yaml_tree(&App::command(), "target/yaml")?;
zora_doc::write_rest_tree(&App::command(), "target/rest")?;
```

`render_yaml` produces a machine-readable description with command metadata,
arguments, options, inherited options, and direct subcommands. `render_rest`
produces reStructuredText suitable for Sphinx documentation.

Use `render_man_with_options` or `write_man_tree_with_options` with
`ManOptions` to set the man section, date, source, and manual name.

Use the nested writers when same-named commands exist under different parents;
deeper descendants are then placed in parent-named directories.

```rust
zora_doc::write_markdown_tree_nested(&App::command(), "target/docs")?;
zora_doc::write_man_tree_nested(&App::command(), "target/man")?;
zora_doc::write_yaml_tree_nested(&App::command(), "target/yaml")?;
zora_doc::write_rest_tree_nested(&App::command(), "target/rest")?;
```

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
    .version("1.0.0")
    .version_template("{name} v{version}") // custom --version output
    .color_choice(zora::ColorChoice::Never)
    .term_width(100)                 // help layout width
    .sort_commands(false)            // keep declaration order
    .sort_flags(true)                // alphabetical flags
    .default_subcommand("serve")     // run when invoked without arguments
    .help_renderer(MyHelpRenderer)   // custom HelpRenderer
    .usage_renderer(MyUsageRenderer) // custom usage line for errors
    .before_help("Custom header")    // raw text before help sections
    .after_help("Custom footer")     // raw text after help sections
    .disable_help_flag()
    .disable_help_command()
    .disable_completion_command()
    .hide_completion_command()       // keep completion usable but hidden
    .disable_no_desc_flag()          // remove completion --no-descriptions
    .disable_version_flag()
    .enable_prefix_matching()
    .enable_case_insensitive()       // match commands and aliases case-insensitively
    .disable_suggestions()
    .silence_usage()                 // omit usage from usage errors
    .silence_errors()                // suppress error output entirely
    .error_prefix("fatal:")          // custom error prefix
    .flag_error_handler(|_, error| error) // rewrite flag parse errors
    .disable_flag_parsing()          // forward raw arguments (wrapper commands)
    .allow_unknown_flags()           // keep unknown flags as positionals
    .ignore_unknown_flags()          // drop unknown flags
    .annotation("owner", "platform") // arbitrary command metadata
    .action(|_| Ok(()));
```

Flags can require `--flag=<value>` with `.require_equals()`, declare mutual
last-one-wins behavior with `.overrides_with("other")`, and positionals can
accept values beginning with `-` via `.allow_hyphen_values()`. Hide flag details
from human-readable output with `.hide_default_value()`, `.hide_env()`,
`.hide_possible_values()`, and `.hide_aliases()`.

Subcommands inherit the nearest ancestor `version_template` unless they set
their own.

Flags can be collected under a heading in `--help` with
`.flag_group(Group::new("network", "Network"))` and `.help_group("network")` on
each flag. Groups render after ungrouped flags in `Group::order` order;
referencing an unknown group fails validation. Flag constraint groups
(`required_together`, `one_required`, `mutually_exclusive`) accept canonical
flag names or long aliases.

## Status

The workspace follows TDD. `zora` covers parsing, validation, help,
completion, hooks, async execution, and configuration. `zora-doc` generates
Markdown, man pages, YAML, and reStructuredText, `zora-derive` maps structs and
enums onto command trees, and `zora-cli` scaffolds projects and adds commands.

Criterion benchmarks cover parsing and help rendering (`cargo bench -p zora`).
Dependency licenses, advisories, and sources are checked with `cargo deny check`
(configured in `deny.toml`), and Dependabot keeps Cargo and GitHub Actions
dependencies current.

Releases are automated with release-plz and crates.io trusted publishing; see
[RELEASING.md](RELEASING.md) for the repository setup and release flow.

## License

Apache-2.0. See [LICENSE](LICENSE).
