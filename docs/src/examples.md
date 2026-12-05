# Examples

The repository ships runnable examples under `crates/zora/examples`,
`crates/zora-derive/examples`, and `crates/zora-doc/examples`. Run any of them
from the workspace root with `cargo run --example <name>` inside the matching
crate, for example:

```bash
cargo run -p zora --example hello -- Alice
cargo run -p zora-derive --example derive_app -- add "buy milk"
```

## Hello world

```rust
{{#include ../../crates/zora/examples/hello.rs}}
```

## Flags

Typed values, defaults, possible values, counts, and boolean flags.

```rust
{{#include ../../crates/zora/examples/flags.rs}}
```

## Subcommands

Persistent flags are inherited by subcommands.

```rust
{{#include ../../crates/zora/examples/subcommands.rs}}
```

## Overriding flags

`overrides_with` implements last-one-wins behavior between flags.

```rust
{{#include ../../crates/zora/examples/overrides.rs}}
```

## Building the tree at runtime

`add_subcommand` and `add_flag` let plugins and configuration files extend the
command tree after it is constructed.

```rust
{{#include ../../crates/zora/examples/dynamic.rs}}
```

## Derive macros

```rust
{{#include ../../crates/zora-derive/examples/derive_app.rs}}
```

## Shell completion scripts

```rust
{{#include ../../crates/zora/examples/completion.rs}}
```

## Generated documentation

`zora-doc` writes Markdown, reStructuredText, YAML, and man pages for a command
tree. See `crates/zora-doc/examples/generate_docs.rs` for a complete example.

```rust
zora_doc::write_markdown_tree(&App::command(), "target/docs")?;
zora_doc::write_rest_tree(&App::command(), "target/rest")?;
zora_doc::write_yaml_tree(&App::command(), "target/yaml")?;
zora_doc::write_man_tree(&App::command(), "target/man")?;
```
