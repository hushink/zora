# zora

一个参考 cobra、面向 Rust 的现代命令行框架。

[English](README.md)

zora 的核心是**运行时命令树**：构造命令、挂载 flag 与位置参数，解析、帮助、
错误、补全与生命周期钩子交给 zora。它是 Rust 原生设计，而不是 cobra 的逐行移植。

## 特性

- GNU/POSIX 解析：`--flag value`、`--flag=value`、`-fvalue`、`-f=value`、
  短 flag 组合、`--` 终止符、flag 与位置参数交错。
- persistent flag 向子命令继承、声明式位置参数、类型化取值
  （`get_one` / `get_many` / `try_get_*`）。
- 生命周期钩子：persistent pre-run（根 → 叶）、pre-run、action、post-run、
  persistent post-run（叶 → 根）。
- 自动 help：命令分组、aliases、示例、颜色、Unicode 对齐、终端宽度折行。
- bash/zsh/fish/PowerShell 补全脚本与动态补全回调。
- did-you-mean 建议、deprecated 命令与 flag、hidden 命令、前缀匹配、命令分组。
- 可选 `async` handler，不绑定任何 runtime。
- `--no-default-features` 构建时核心**零第三方依赖**。

## 快速开始

```toml
[dependencies]
zora = "0.1"
```

```rust
use zora::{Command, Flag, Positional, ValueParser};

fn main() -> zora::ExitCode {
    Command::new("greet")
        .about("向某人问好")
        .flag(
            Flag::new("shout", ValueParser::bool())
                .short('s')
                .help("大声问好"),
        )
        .positional(Positional::new("name").optional())
        .action(|ctx| {
            let name = ctx
                .matches
                .get_positional("name")
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_else(|| "世界".to_owned());
            let greeting = format!("你好，{name}！");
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

`run()` 解析进程参数、按需打印 help/version、执行钩子与 action，并返回退出码
（默认：成功 0、用法错误 2、运行时错误 1）。

## Shell 补全

```bash
greet completion bash > ~/.local/share/bash-completion/completions/greet
greet completion zsh > "${fpath[1]}/_greet"
greet completion fish > ~/.config/fish/completions/greet.fish
greet completion powershell | Out-String | Invoke-Expression
```

动态候选可挂在命令、flag 或位置参数上：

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

## Async

启用 `async` feature，使用 `*_async` 注册与异步运行入口；zora 不绑定 runtime：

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

## Feature

| Feature | 默认 | 作用 |
|---|---|---|
| `color` | 开 | ANSI 颜色（`anstyle`）与 Unicode 宽度（`unicode-width`） |
| `async` | 关 | 异步 handler 与钩子 |

使用 `--no-default-features` 得到零依赖核心。

## 配置

```rust
Command::new("app")
    .bin_name("my-app")              // usage/version/补全中的显示名
    .color_choice(zora::ColorChoice::Never)
    .term_width(100)                 // help 排版宽度
    .sort_commands(false)            // 保持声明顺序
    .sort_flags(true)                // flag 字母序
    .disable_help_flag()
    .disable_help_command()
    .disable_completion_command()
    .disable_version_flag()
    .enable_prefix_matching()
    .disable_suggestions()
    .action(|_| Ok(()));
```

## 状态

当前为 `0.1.0`，严格 TDD。测试覆盖解析、校验、help、补全、钩子、async 执行与配置。

后续里程碑：`zora-doc`（markdown/man 文档生成）、`zora-derive`（derive 宏）、
`zora-cli`（项目脚手架）。

## 许可证

Apache-2.0，详见 [LICENSE](LICENSE)。
