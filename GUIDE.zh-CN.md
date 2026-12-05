# zora 用户指南

本指南按任务介绍 zora。简短概览见 [README.zh-CN.md](https://github.com/hushink/zora/blob/main/README.zh-CN.md)，API
细节可用 `cargo doc --open -p zora` 查看。

## 安装

```bash
cargo add zora
cargo add zora-derive   # 可选：derive 宏
cargo add zora-doc      # 可选：文档生成
```

zora 要求 Rust 1.95 或更高版本。使用 `--no-default-features` 构建时，核心
没有第三方依赖。

## 第一个命令（builder）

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

`Command::run` 解析 `std::env::args_os()`，按需输出 help/version，并把用法错误
映射为退出码 `2`、运行时错误映射为 `1`。

## 第一个命令（derive）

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

完整示例见 `crates/zora-derive/examples/derive_app.rs`。

## Flag

```rust
Flag::new("config", ValueParser::path())
    .short('c')
    .alias("configuration")          // 长别名
    .value_name("FILE")
    .default_value("config.toml")
    .env("APP_CONFIG")
    .help("Configuration file")
    .help_group("config")            // 需先通过 Command::flag_group 声明
```

常用选项：

- `.multiple()` 与 `.value_delimiter(',')`：重复或分隔取值。
- `.possible_values(["auto", "never"])`：限制取值。
- `.required()`：必填。
- `.default_missing_value("auto")`：`--color[=WHEN]` 形式。
- `.require_equals()`：要求 `--flag=<value>`；短 flag 使用 `-f=<value>`，
  有默认缺失值时仍可单独使用。
- `.overrides_with("other")`：互斥且最后出现者生效。支持长别名、在组内传递，
  且覆盖必填 flag 的 flag 出现时即视为满足该必填约束。
- `.hide_default_value()`、`.hide_env()`、`.hide_possible_values()`、
  `.hide_aliases()`：隐藏人类可读输出中的细节。
- `.deprecated("use --new")`、`.hidden()`：生命周期元数据。
- `.complete_values(|ctx| ...)`：动态补全。

Flag 约束：

```rust
Command::new("app")
    .flag(Flag::new("user", ValueParser::string()))
    .flag(Flag::new("password", ValueParser::string()))
    .required_together(["user", "password"])
    .mutually_exclusive(["json", "yaml"])
    .one_required(["token", "user"])
```

约束组接受规范 flag 名或长别名，并在默认值与环境变量回退之后检查。

在命令上调用 `.enable_flag_normalization()` 可让长 flag 名和别名中的 `_` 与
`-` 等价。规范化作用于解析、约束组、override 声明和补全；规范化后会发生
命名冲突的 flag 声明会被 `validate()` 拒绝。

## 位置参数

```rust
Command::new("app")
    .positional(Positional::new("file").help("Input file"))
    .positional(
        Positional::new("rest")
            .num_args(0..)
            .allow_hyphen_values(),
    )
```

`allow_hyphen_values` 允许未知的 `-`/`--` token 作为位置参数值；已知 flag 仍
正常解析，`--` 终止符始终有效。

## 命令树

```rust
Command::new("app")
    .subcommand(Command::new("serve").alias("s").action(|_| Ok(())))
    .subcommand(Command::new("status").hidden().action(|_| Ok(())))
    .default_subcommand("serve")
    .enable_prefix_matching()
    .enable_case_insensitive()
```

- `alias` 与 `default_subcommand` 接受名称或别名。
- `enable_prefix_matching` 接受唯一前缀，如 `sta` 匹配 `status`。
- `enable_case_insensitive` 让子命令名和别名不区分 ASCII 大小写。
- `group` / `in_group` 按标题显示子命令。
- `allow_external_subcommands` 会捕获未知子命令名及其后全部原始参数，可通过
  `Matches::external_subcommand()` 读取；已知子命令仍然优先。未启用时未知
  子命令会报错。
- `traverse_children` 让进入子命令后仍可使用祖先命令的本地 flag；持久 flag
  无论是否启用都始终继承。

## Help 与错误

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

`Ctx::out`、`Ctx::err`、`Ctx::input` 会把 handler 的 I/O 路由到执行时注入的
流。测试中可使用 `run_with_io` 或 `run_with_io_and_input`。

## Async

启用 `async` feature：

```toml
zora = { version = "0.2", features = ["async"] }
```

然后使用 `action_async`、`pre_run_async` 等异步钩子。zora 不依赖任何运行时，
由调用方驱动 future。

## Shell 补全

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

通过内置 `completion` 命令生成脚本：

```bash
app completion bash > /etc/bash_completion.d/app
app completion zsh > "${fpath[1]}/_app"
app completion fish > ~/.config/fish/completions/app.fish
app completion powershell | Out-String | Invoke-Expression
```

`--no-descriptions` 会让脚本调用 `__completeNoDesc`。可用
`hide_completion_command` 或 `disable_no_desc_flag` 定制内置命令。

## 文档生成

`zora-doc` 可生成 Markdown、reStructuredText、YAML 和 man 页面：

```rust
zora_doc::write_markdown_tree(&App::command(), "target/docs")?;
zora_doc::write_rest_tree(&App::command(), "target/rest")?;
zora_doc::write_yaml_tree(&App::command(), "target/yaml")?;
zora_doc::write_man_tree(&App::command(), "target/man")?;
```

不同父命令下存在同名子命令时使用 `_nested` 版本。完整示例见
`crates/zora-doc/examples/generate_docs.rs`。

## 脚手架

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

`--license` 支持 `MIT`、`Apache-2.0`、`BSD-2-Clause`、`BSD-3-Clause`、
`ISC`、`Unlicense` 与 `Zlib`，并生成对应的 `LICENSE` 文件；不支持的 SPDX
标识会被拒绝。`zora add` 会把命令插入生成项目的 `// zora:add-commands`
标记处，支持任意 `parent:child:leaf` 深度，拒绝父命令不存在的路径，并能从
`Command::new` 调用和 `#[derive(ZoraSubcommand)]` 变体中检测重复命令。

## 测试命令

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

`try_run_from` 不执行 I/O；`run_with_io` 可捕获 help、错误和 handler 输出。

## Feature flags

| Feature | 默认 | 用途 |
|---|---|---|
| `color` | 是 | ANSI 颜色与 Unicode help 排版 |
| `async` | 否 | 异步 handler 与钩子 |

使用 `--no-default-features` 构建无第三方依赖的核心。
