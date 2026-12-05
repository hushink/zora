# zora

[![CI](https://github.com/hushink/zora/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/hushink/zora/actions/workflows/ci.yml)
[![Release](https://github.com/hushink/zora/actions/workflows/release.yml/badge.svg?branch=main)](https://github.com/hushink/zora/actions/workflows/release.yml)

一个参考 cobra、面向 Rust 的现代命令行框架。

[文档站](https://hushink.github.io/zora/) · [English](README.md) ·
[用户指南](GUIDE.zh-CN.md) · [English guide](GUIDE.md)

zora 的核心是**运行时命令树**：构造命令、挂载 flag 与位置参数，解析、帮助、
错误、补全与生命周期钩子交给 zora。它是 Rust 原生设计，而不是 cobra 的逐行移植。

## 特性

- GNU/POSIX 解析：`--flag value`、`--flag=value`、`-fvalue`、`-f=value`、
  短 flag 组合、`--` 终止符、flag 与位置参数交错、`--color[=WHEN]`
  形式的可选值 flag、require-equals 取值，以及以 `-` 开头的位置参数值；
  可选的 flag 名规范化让 `_` 与 `-` 等价。
- 未知子命令透传（通过 `Matches` 读取），以及 TraverseChildren 风格的解析：
  进入子命令后仍可访问祖先命令的本地 flag。
- persistent flag 向子命令继承、声明式位置参数、类型化取值
  （`get_one` / `get_many` / `try_get_*`），包括 Duration、IP/SocketAddr
  和 NonZero 整数。
- 生命周期钩子：persistent pre-run（根 → 叶）、pre-run、action、post-run、
  persistent post-run（叶 → 根）。
- 自动 help：命令分组、aliases、示例、颜色、Unicode 对齐、对 CJK 友好的终端宽度折行。
- bash/zsh/fish/PowerShell 补全脚本与动态补全回调。
- did-you-mean 建议、deprecated 命令与 flag、hidden 命令与 flag、长 flag 别名、自定义 flag 取值占位符、环境变量回退、未知 flag 透传、前缀匹配、命令分组、command/flag annotations。
- 可选 `async` handler，不绑定任何 runtime。
- 配套 crate：`zora-derive`（derive 宏）、`zora-doc`（Markdown/man/YAML/reStructuredText
  文档生成）与 `zora-cli`（项目脚手架）。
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
        .positional(Positional::new("name").optional().help("要问候的名字"))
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

## I/O 注入

`Ctx` 让 action 可以拿到当前命令名，并读写可注入的标准流：

```rust
use std::io::Write;

Command::new("greet")
    .action(|ctx| {
        writeln!(ctx.out(), "你好，来自 {}", ctx.command_name()).unwrap();
        Ok(())
    })
    .run();
```

`run_with_io(args, out, err)` 和
`run_with_io_and_input(args, input, out, err)` 会把 help、错误和 `Ctx`
输出统一路由到传入的 reader/writer；writer/reader 由执行过程持有，
如果需要在执行后检查输出，请使用共享 buffer。对应的异步方法是
`run_async_with_io` 和 `run_async_with_io_and_input`。

## 脚手架

`zora-cli` 提供 `zora` 二进制，用内嵌模板创建新项目。

```bash
cargo install zora-cli
zora new my-app
zora new my-app --builder
zora new my-app --git
zora new my-app --path ./services
zora new my-app --description "部署助手" --author "Ada" --license MIT
zora new my-app --ci
zora new my-app --dry-run
zora add deploy
zora add deploy --about "部署应用"
```

默认模板使用 `zora-derive`；`--builder` 生成 builder 风格示例。
`--description`、`--author`、`--license` 会写入 `Cargo.toml`，description
同时作为应用的 about 文本；`--license` 支持 `MIT`、`Apache-2.0`、
`BSD-2-Clause`、`BSD-3-Clause`、`ISC`、`Unlicense` 与 `Zlib`，并生成对应的
`LICENSE` 文件；`--ci` 会额外生成 `.github/workflows/ci.yml`；
`--dry-run` 只打印文件计划，不写入磁盘。生成的项目依赖当前 zora 发布线。

在生成的项目内运行 `zora add <name>` 可追加子命令；
`zora add parent:child:leaf` 可在已有父命令下添加任意深度的命令，拒绝父命令
不存在的路径，并能检测由 `Command::new` 或 `#[derive(ZoraSubcommand)]` 声明的
重复命令。命令会插入到 `src/main.rs` 的 `// zora:add-commands` 标记之后、
`.run()` 之前。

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

回调可通过 `ctx.flag_value`、`ctx.flag_values` 与 `ctx.flag_present` 读取 partial
之前已解析的 flag 状态（尽力而为）。待填值 flag、`--flag=` 以及 `-f=value` 这类短
flag 内联值也会自动补全。补全候选还包含合成的 `help`、`completion` 命令、它们
的目标以及支持的 shell。生成的脚本会在目标 shell 支持时应用 `Directive`。

回调可用 `CompletionResult::with_active_help("pick a profile")` 附加提示。
ActiveHelp 会在候选之后以 `:activehelp` 协议行输出，生成的脚本会在 shell
的消息区域显示。使用 `--no-descriptions` 生成脚本时，脚本会调用
`__completeNoDesc` 协议命令，应用将省略候选描述。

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

## Derive 宏

`zora-derive` 提供两个派生宏：

- `ZoraParser`：从结构体及其命名字段构建命令。
- `ZoraSubcommand`：把枚举的每个变体挂载为子命令。

字段默认映射为 flag；`#[zora(positional)]` 将字段变为位置参数，
`#[zora(subcommand)]` 挂载嵌套枚举，`#[zora(flatten)]` 合并另一个
`ZoraParser` 结构体的字段。文档注释会自动成为命令的 `about`/`long_about`
以及 flag/位置参数的 help，显式属性优先。

### 命令属性

适用于 `ZoraParser` 结构体或 `ZoraSubcommand` 变体。

| 属性 | 作用 |
|---|---|
| `name = "..."` | 覆盖命令名（默认使用 kebab-case）。 |
| `about`、`long_about`、`before_help`、`after_help` | 设置对应的帮助文本部分。 |
| `version = "..."`、`version_template = "..."` | 设置版本号与 `--version` 模板（`{name}`、`{version}`）。 |
| `bin_name = "..."` | 覆盖显示的二进制名称。 |
| `alias = "..."` | 添加命令别名；可重复。 |
| `default_subcommand = "..."` | 未提供子命令时运行的默认子命令。 |
| `hidden` | 在帮助中隐藏命令。 |
| `deprecated = "..."` | 将命令标记为 deprecated 并显示消息。 |
| `disable_flag_parsing` | 把所有参数都当作位置参数。 |
| `allow_unknown_flags` | 将未知 flag 收集为位置参数。 |
| `ignore_unknown_flags` | 丢弃未知 flag。 |
| `normalize_flag_names` | 长 flag 名中的 `_` 与 `-` 等价。 |
| `allow_external_subcommands` | 捕获未知子命令及其原始参数。 |
| `traverse_children` | 进入子命令后仍保留祖先的本地 flag。 |
| `error_prefix = "..."` | 为该命令报告的错误添加前缀。 |
| `annotation = "key=value"` | 附加元数据；可重复。 |
| `action = "path"` | 绑定同步 action。 |
| `action_async = "path"` | 绑定异步 action；需要 `async` feature。 |
| `persistent_pre_run_async`、`pre_run_async`、`post_run_async`、`persistent_post_run_async` | 绑定异步生命周期钩子；需要 `async` feature。 |

### 字段属性

适用于 `ZoraParser` 结构体或 `ZoraSubcommand` 变体的命名字段。

| 属性 | 适用位置 | 作用 |
|---|---|---|
| `name = "..."` | Flag、位置参数 | 覆盖自动生成的名称。 |
| `short = 'x'` | Flag | 添加短 flag。 |
| `alias = "..."` | Flag | 添加长 flag 别名；可重复。 |
| `value_name = "..."` | Flag | 设置取值占位符。 |
| `help = "..."` | Flag、位置参数 | 设置 help 文本。 |
| `positional` | 字段 | 将字段作为位置参数而非 flag。 |
| `global` | Flag | 声明为向子命令继承的 persistent flag。 |
| `required` | Flag、位置参数 | 标记为必填。 |
| `require_equals` | Flag | 要求 `--flag=<value>`（短 flag 为 `-f=<value>`）。 |
| `allow_hyphen_values` | 位置参数 | 接受以 `-`/`--` 开头的值。 |
| `default = "..."` | Flag | 设置默认值。 |
| `default_missing = "..."` | Flag | 设置可选值的缺失回退值。 |
| `env = "..."` | Flag | 添加环境变量回退。 |
| `value_delimiter = ','` | Flag | 按分隔符拆分取值。 |
| `value_parser = "expr"` | Flag | 为无内建解析器的类型提供解析表达式。 |
| `possible_values = "a,b"` | Flag、位置参数 | 限制允许的取值。 |
| `overrides_with = "..."` | Flag | 声明互斥且最后出现者生效；支持逗号分隔多个目标。 |
| `hidden` | Flag | 在帮助中隐藏 flag。 |
| `deprecated = "..."` | Flag | 将 flag 标记为 deprecated 并显示消息。 |
| `help_group = "..."` | Flag | 放入由 `Command::flag_group` 声明的帮助分组。 |
| `hide_default_value`、`hide_env`、`hide_possible_values`、`hide_aliases` | Flag | 在人类可读帮助与文档中隐藏对应细节。 |
| `annotation = "key=value"` | Flag | 附加元数据；可重复。 |
| `subcommand` | 字段 | 挂载 `ZoraSubcommand` 枚举；支持 `Option`、`Vec` 与普通类型。 |
| `flatten` | 字段 | 合并另一个 `ZoraParser` 结构体；不能与其他字段属性组合。 |
| `skip` | 字段 | 从命令树中排除该字段。 |

```rust
use zora_derive::{ZoraParser, ZoraSubcommand};

#[derive(ZoraParser)]
#[zora(name = "app", about = "演示应用")]
struct App {
    #[zora(short = 'v', help = "输出详细信息")]
    verbose: bool,
    #[zora(subcommand)]
    commands: Commands,
}

#[derive(ZoraSubcommand)]
enum Commands {
    /// 启动服务
    #[zora(action = "serve")]
    Serve {
        #[zora(short = 'p', help = "端口", default = "8080")]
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

## 文档生成

`zora-doc` 渲染 Markdown、roff man 页面、YAML 描述与 reStructuredText，并为可见命令树逐命令写文件。
子命令页面会列出从祖先命令继承的 persistent flag。

```rust
zora_doc::write_markdown_tree(&App::command(), "target/docs")?;
zora_doc::write_man_tree(&App::command(), "target/man")?;
zora_doc::write_yaml_tree(&App::command(), "target/yaml")?;
zora_doc::write_rest_tree(&App::command(), "target/rest")?;
```

`render_yaml` 生成机器可读描述，包含命令元数据、位置参数、选项、继承选项和直接子命令。
`render_rest` 生成适合 Sphinx 文档的 reStructuredText。

使用 `render_man_with_options` 或 `write_man_tree_with_options` 配合
`ManOptions` 可设置 man section、date、source 和 manual 名称。

当不同父命令下存在同名子命令时，使用嵌套写入接口：更深层命令会写入以父命令
命名的目录，避免互相覆盖。

```rust
zora_doc::write_markdown_tree_nested(&App::command(), "target/docs")?;
zora_doc::write_man_tree_nested(&App::command(), "target/man")?;
zora_doc::write_yaml_tree_nested(&App::command(), "target/yaml")?;
zora_doc::write_rest_tree_nested(&App::command(), "target/rest")?;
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
    .version("1.0.0")
    .version_template("{name} v{version}") // 自定义 --version 输出
    .color_choice(zora::ColorChoice::Never)
    .term_width(100)                 // help 排版宽度
    .sort_commands(false)            // 保持声明顺序
    .sort_flags(true)                // flag 字母序
    .default_subcommand("serve")     // 无参数时运行
    .help_renderer(MyHelpRenderer)   // 自定义 HelpRenderer
    .usage_renderer(MyUsageRenderer) // 自定义错误 usage
    .before_help("自定义页眉")        // help 段落前的原始文本
    .after_help("自定义页脚")         // help 段落后的原始文本
    .disable_help_flag()
    .disable_help_command()
    .disable_completion_command()
    .hide_completion_command()       // 保留 completion 但隐藏
    .disable_no_desc_flag()          // 移除 completion 的 --no-descriptions
    .disable_version_flag()
    .enable_prefix_matching()
    .enable_case_insensitive()       // 命令名与别名不区分大小写
    .disable_suggestions()
    .silence_usage()                 // 用法错误中省略 usage
    .silence_errors()                // 完全关闭错误输出
    .error_prefix("fatal:")          // 自定义错误前缀
    .flag_error_handler(|_, error| error) // 重写 flag 解析错误
    .disable_flag_parsing()          // 透传原始参数（wrapper 命令）
    .allow_unknown_flags()           // 未知 flag 保留为位置参数
    .ignore_unknown_flags()          // 忽略未知 flag
    .annotation("owner", "platform") // 任意命令元数据
    .action(|_| Ok(()));
```

flag 可通过 `.require_equals()` 要求 `--flag=<value>` 形式，通过
`.overrides_with("other")` 声明互斥且最后出现者生效；位置参数可通过
`.allow_hyphen_values()` 接受以 `-` 开头的值。可用 `.hide_default_value()`、
`.hide_env()`、`.hide_possible_values()`、`.hide_aliases()` 隐藏人类可读输出中的
flag 细节。

子命令会继承最近祖先的 `version_template`，除非自己设置了模板。

可用 `.flag_group(Group::new("network", "Network"))` 与每个 flag 上的
`.help_group("network")` 在 `--help` 中按标题归类。分组会排在未分组 flag
之后，并按 `Group::order` 排序；引用不存在的分组会导致校验失败。
flag 约束组（`required_together`、`one_required`、`mutually_exclusive`）
接受规范 flag 名或长别名。

## 状态

工作区严格 TDD。`zora` 覆盖解析、校验、help、补全、钩子、async 执行与配置；
`zora-doc` 生成 Markdown/man/YAML/reStructuredText 文档；`zora-derive` 把结构体与枚举映射为命令树；
`zora-cli` 负责项目脚手架与添加命令。

提供解析与 help 渲染的 Criterion 基准（`cargo bench -p zora`）。
依赖许可证、安全公告与来源通过 `cargo deny check` 检查（配置见 `deny.toml`），
Dependabot 负责更新 Cargo 依赖与 GitHub Actions。

发布由 release-plz 与 crates.io 信任发布自动完成；仓库配置与发布流程见
[RELEASING.md](RELEASING.md)。

## 许可证

Apache-2.0，详见 [LICENSE](LICENSE)。
