# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- `zora-derive`: `ZoraParser` and `ZoraSubcommand` derive macros, with
  `trybuild` compile-fail coverage.
- `zora-derive`: `#[zora(action = "...")]` action binding, doc-comment
  `about`/`long_about`/help fallback, `#[zora(skip)]`, and comma-separated
  `possible_values` on flags and positionals.
- `zora-derive`: `#[zora(action_async = "...")]` binds async handlers when
  zora's `async` feature is enabled.
- `zora-derive`: `value_parser = "..."` supplies a custom parser expression for
  otherwise unsupported field types, and `pre_run_async`,
  `post_run_async`, `persistent_pre_run_async`, and
  `persistent_post_run_async` bind async lifecycle hooks.
- `zora-doc`: Markdown and man page rendering plus command-tree file
  generation.
- `zora-doc`: subcommand pages render inherited persistent flags under
  `Global Flags` / `GLOBAL OPTIONS`, including flags from all ancestors.
- `zora-doc`: Markdown tables escape pipes and newlines, and man pages escape
  lines that roff would treat as control macros.
- `zora-doc`: man pages include aliases, examples, and deprecated command
  markers.
- `zora-doc`: `write_markdown_tree_nested` and `write_man_tree_nested` write
  deeper descendants into parent-named directories, so same-named commands
  under different parents no longer overwrite each other.
- `zora-cli`: a `zora` binary with `new` scaffolding, embedded derive/builder
  templates, and optional git initialization.
- `zora-cli`: binary-level integration coverage for help, version, scaffolding,
  and error exits.
- `zora-cli`: `zora new --path <DIR>` creates the project inside a chosen
  parent directory.
- Rustdoc examples for the crate overview, `Command`, `Flag`, `Positional`, and
  `Matches`.
- Property-based parser tests covering flag presence, short clusters, `--`
  terminator behavior, and panic freedom for arbitrary tokens.
- A bash end-to-end test that sources the generated completion script and
  exercises the `__complete` protocol.
- Core introspection accessors for command, flag, and positional metadata.
- `Command::usage_for_path` returns the full usage line for a command path.
- `zora-doc`: generated subcommand pages show full invocation paths in usage
  lines and man synopses.
- `Flag::hidden` (and `#[zora(hidden)]` in derives) keeps a flag out of help,
  completion, and generated documentation while still accepting it on input.
- `Flag::value_name` (and `#[zora(value_name = "FILE")]`) customizes the value
  placeholder shown in help and generated documentation.
- `Flag::default_missing_value` (and `#[zora(default_missing = "...")]`)
  supports optional-value flags such as `--color[=WHEN]` without consuming the
  following token.
- `Command::disable_flag_parsing` (and `#[zora(disable_flag_parsing)]`) forwards
  all remaining tokens, including flags and `--`, to a variadic positional;
  `Matches::get_positional_many` reads the collected values.
- `Command::allow_unknown_flags` (and `#[zora(allow_unknown_flags)]`) collects
  unknown flags as positional arguments while known flags and subcommands
  continue to parse normally.
- `Command::persistent_flags` for reading the flags a command exposes to its
  descendants.
- `Command::configure_subcommand` for attaching behavior to derived trees.
- `Command::default_subcommand` (and `#[zora(default_subcommand = "...")]`)
  dispatches to a named subcommand when invoked without arguments.
- `Command::before_help` and `after_help` (also derive attributes) render raw
  text around the help sections.
- Stricter command validation: flag constraints must reference known flags and
  cannot be empty or repeat a flag; command group identifiers must be unique
  and referenced correctly; flag and positional names must be non-empty,
  positional names unique, and flag names free of `=` and whitespace; command
  names cannot contain path separators or be `.`/`..`; command aliases must be
  non-empty and unique; default flag values must be one of the declared
  possible values.

## [0.1.0] - TBD

### Added

- Runtime command tree with consuming builders and `&mut` registration.
- GNU/POSIX flag parsing, short clusters, `--` terminator, interspersed
  positionals, and persistent flag inheritance.
- Declarative positional arguments with arity ranges and argument validators
  (`exact`, `min`, `max`, `range`, `only_valid`, `match_all`, `arbitrary`).
- Positional arguments accept `help` text, rendered in a new `Arguments` help
  section and in generated Markdown/man argument tables.
- `HelpSection::Arguments` for controlling the arguments help section.
- `zora-derive`: doc comments on positional fields become argument help.
- Typed `ValueParser` support: booleans, characters, strings, OS strings,
  paths, 8/16/32/64/128-bit and pointer-sized integers, floats, counts,
  multi-values, delimiters, possible values, and custom `FromStr` parsers.
- `zora-derive` maps `char`, `u128`, and `i128` fields to the matching parsers.
- `get_one`, `get_many`, `try_get_one`, `try_get_many`, `get_flag`,
  `get_positional`, `get_count`, `args_len_at_dash`, and `value_source`.
- Lifecycle hooks: `persistent_pre_run`, `pre_run`, `post_run`,
  `persistent_post_run` with short-circuiting errors.
- Help rendering with groups, aliases, examples, long descriptions,
  required/default/possible-value annotations, sorting toggles, colors,
  Unicode-width alignment, and terminal-width wrapping that also breaks
  overlong unspaced text such as CJK descriptions.
- Built-in help, completion, and version flags/subcommands with opt-out
  switches. Subcommands that define a version accept `--version` and print
  their own version line.
- Subcommand help usage includes `[flags]` when only inherited persistent
  flags are available.
- Shell completion scripts for bash, zsh, fish, and PowerShell plus the
  hidden `__complete` protocol and dynamic completion callbacks.
- Completion callbacks expose best-effort flag values and presence through
  `CompletionCtx::flag_value`, `flag_values`, and `flag_present`.
- Completion fills static possible values for a pending flag and after
  `--flag=` or a short inline value (`-f=value`, `-fvalue`).
- Completion suggests synthesized `help` and `completion` commands, shell names
  and flags after `completion`, and subcommands after `help`.
- Generated completion scripts apply directives where the shell supports them:
  bash handles `default`, `nofilecomp`, `nospace`, `keeporder`, and `error`;
  zsh, fish, and PowerShell handle descriptions, ordering, and error reporting.
- Did-you-mean suggestions (configurable/disableable), `SuggestFor`,
  deprecated commands/flags, hidden commands, aliases, and prefix matching.
- Flag constraints: `required`, `required_together`, `one_required`, and
  `mutually_exclusive`.
- Errors with `error:`/`tip:`/`Usage:`/`caused by:` formatting and
  `ExitCode` mapping (`0` success, `2` usage, `1` runtime by default).
- `silence_errors` and `silence_usage` control built-in error reporting while
  preserving the returned exit code.
- `async` feature with async actions/hooks and `run_async`, with no runtime
  dependency.
- `no-default-features` builds a dependency-free core.

[Unreleased]: https://gitee.com/hushink/zora/compare/v0.1.0...HEAD
[0.1.0]: https://gitee.com/hushink/zora/releases/tag/v0.1.0
