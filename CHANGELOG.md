# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.17](https://github.com/hushink/zora/compare/zora-v0.2.16...zora-v0.2.17) - 2026-12-05

### Other

- tabulate derive macro attributes in the READMEs

## [0.2.16](https://github.com/hushink/zora/compare/zora-v0.2.15...zora-v0.2.16) - 2026-12-05

### Added

- *(zora)* add flag normalization, external subcommands, and traversal
- *(zora-derive)* expose normalization, external subcommands, and traversal
- *(zora-cli)* validate add paths and generate more licenses

### Other

- add an mdbook and document the new features

## [0.2.15](https://github.com/hushink/zora/compare/zora-v0.2.14...zora-v0.2.15) - 2026-12-05

### Added

- add mutual flag overrides
- *(zora-cli)* support deeply nested zora add paths
- *(zora-cli)* generate license files for MIT and Apache-2.0

### Other

- add user guides and examples
- *(zora-cli)* move license year test after helpers

## [0.2.14](https://github.com/hushink/zora/compare/zora-v0.2.13...zora-v0.2.14) - 2026-12-05

### Added

- *(zora-cli)* support one level of nested zora add

## [0.2.13](https://github.com/hushink/zora/compare/zora-v0.2.12...zora-v0.2.13) - 2026-12-05

### Added

- hide flag details and inherit version templates

## [0.2.12](https://github.com/hushink/zora/compare/zora-v0.2.11...zora-v0.2.12) - 2026-12-05

### Added

- *(zora-cli)* add --ci workflow template

## [0.2.11](https://github.com/hushink/zora/compare/zora-v0.2.10...zora-v0.2.11) - 2026-12-05

### Added

- add require-equals flags and hyphen positionals

## [0.2.10](https://github.com/hushink/zora/compare/zora-v0.2.9...zora-v0.2.10) - 2026-12-05

### Added

- add case-insensitive command matching

## [0.2.9](https://github.com/hushink/zora/compare/zora-v0.2.8...zora-v0.2.9) - 2026-12-05

### Added

- *(zora-cli)* add zora add command

## [0.2.8](https://github.com/hushink/zora/compare/zora-v0.2.7...zora-v0.2.8) - 2026-12-05

### Added

- resolve flag aliases in constraint groups

## [0.2.7](https://github.com/hushink/zora/compare/zora-v0.2.6...zora-v0.2.7) - 2026-12-05

### Added

- add flag aliases, version templates, and scaffold dry-run

## [0.2.6](https://github.com/hushink/zora/compare/zora-v0.2.5...zora-v0.2.6) - 2026-12-05

### Added

- add ReST docs, completion options, and flag error hook

## [0.2.5](https://github.com/hushink/zora/compare/zora-v0.2.4...zora-v0.2.5) - 2026-12-05

### Other

- *(deps)* bump the cargo group across 1 directory with 2 updates

## [0.2.4](https://github.com/hushink/zora/compare/zora-v0.2.3...zora-v0.2.4) - 2026-12-05

### Other

- *(ci)* harden dependency and workflow maintenance

## [0.2.3](https://github.com/hushink/zora/compare/zora-v0.2.2...zora-v0.2.3) - 2026-12-05

### Added

- add YAML docs, no-description completion, and derive options

## [0.2.2](https://github.com/hushink/zora/compare/zora-v0.2.1...zora-v0.2.2) - 2026-12-05

### Added

- add flag help groups, active help, and scaffold metadata

## [0.2.1](https://github.com/hushink/zora/compare/zora-v0.2.0...zora-v0.2.1) - 2026-12-05

### Added

- add unknown-flag ignoring, annotations, error prefixes, and man options

## [0.2.0](https://github.com/hushink/zora/compare/zora-v0.1.0...zora-v0.2.0) - 2026-12-05

### Added

- *(derive)* support flatten, value delimiters, and deprecation
- *(flag)* add environment variable fallbacks
- *(value)* add duration, network address, and NonZero parsers
- *(core)* wire custom help and usage renderers
- *(core)* [**breaking**] inject standard streams through Ctx

## [0.1.0](https://github.com/hushink/zora/releases/tag/zora-v0.1.0) - 2026-12-05

### Added

- support char and 128-bit integer values
- allow collecting unknown flags as positionals
- *(cli)* support --path for scaffolding
- support raw argument passthrough commands
- support optional-value flags
- add default subcommands, custom help text, and derive hooks
- *(completion)* complete built-in commands and inline values
- *(core)* allow silencing error and usage output
- *(completion)* apply directives in generated shell scripts
- expose full usage paths and use them in generated docs
- *(core)* expose positional count before the -- terminator
- add custom flag value placeholders
- hide flags from help, completion, and documentation
- add help text for positional arguments
- *(dx)* add async derive actions and richer completion
- *(doc)* add nested tree writers for colliding command names
- *(doc)* render inherited persistent flags on subcommand pages
- *(core)* validate command metadata and expose persistent flags
- *(derive)* add actions, doc comments, skip, and possible values
- *(core)* allow configuring subcommands by name
- *(core)* expose metadata accessors for documentation
- *(core)* add zora command-line framework

### Fixed

- *(core)* harden command names and aliases
- *(help)* wrap unspaced CJK text by display width
- *(core)* reject unparseable flag names
- *(help)* include inherited flags in subcommand usage
- *(core)* support version flags on subcommands
- *(core)* reject default values outside possible values

### Other

- *(completion)* avoid unused mut on non-Windows
- *(completion)* use a working bash on Windows
- document the release process
- *(completion)* exercise the bash script end to end
- add property-based parser coverage
- add runnable examples for core APIs
- add an end-to-end arguments example
- apply rustfmt to the help test
- add parsing and help rendering benchmarks
- test on Windows and macOS and check rustdoc
- document zora-cli scaffolding
- document derive macros and documentation generation
- add README, changelog, license, and examples
- add integration suite for zora behavior

[Unreleased]: https://github.com/hushink/zora/compare/zora-v0.1.0...HEAD
