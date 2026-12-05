use std::path::PathBuf;

use zora::Parsed;
use zora_derive::{ZoraParser, ZoraSubcommand};

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(
    name = "app",
    about = "Demo application",
    version = "1.2.3",
    alias = "a"
)]
struct App {
    #[zora(short = 'v', help = "Verbose output")]
    verbose: bool,
    #[zora(help = "Config file", default = "config.toml")]
    config: Option<String>,
    #[zora(help = "Output path", positional)]
    output: Option<PathBuf>,
    #[zora(subcommand)]
    commands: Commands,
}

#[derive(ZoraSubcommand)]
#[allow(dead_code)]
enum Commands {
    #[zora(about = "Start the server")]
    Serve {
        #[zora(short = 'p', help = "Port", default = "8080")]
        port: u16,
        #[zora(help = "Bind address", positional)]
        address: Option<String>,
    },
    #[zora(about = "Show status")]
    Status,
    #[zora(about = "Long running task", hidden)]
    StartServer,
}

#[test]
fn builds_command_metadata() {
    let command = App::command();

    assert_eq!(command.name(), "app");
    assert_eq!(command.about_text(), Some("Demo application"));
    assert_eq!(command.version_text(), Some("1.2.3"));
    assert_eq!(command.aliases(), ["a"]);

    let flags: Vec<&str> = command.flags().map(|flag| flag.name()).collect();
    assert_eq!(flags, ["verbose", "config"]);
    assert_eq!(command.positionals()[0].name(), "output");
    assert!(!command.positionals()[0].is_required());

    let names: Vec<&str> = command
        .subcommands()
        .iter()
        .map(|subcommand| subcommand.name())
        .collect();
    assert_eq!(names, ["serve", "status", "start-server"]);
    assert!(command.find_subcommand("start-server").unwrap().is_hidden());

    let serve = command.find_subcommand("serve").unwrap();
    assert_eq!(serve.about_text(), Some("Start the server"));
    let port = serve
        .flags()
        .find(|flag| flag.name() == "port")
        .expect("port flag");
    assert_eq!(port.short_char(), Some('p'));
    assert_eq!(
        port.default_value_raw()
            .map(|value| value.to_string_lossy().into_owned()),
        Some("8080".to_owned())
    );
    assert_eq!(serve.positionals()[0].name(), "address");
    assert!(!serve.positionals()[0].is_required());
}

#[test]
fn builds_commands_with_recent_command_and_flag_features() {
    #[derive(ZoraSubcommand)]
    #[allow(dead_code)]
    enum Features {
        #[zora(
            about = "Feature command",
            ignore_unknown_flags,
            error_prefix = "feature:",
            annotation = "team=infra"
        )]
        Run {
            #[zora(help_group = "output", annotation = "kind=format")]
            format: Option<String>,
        },
    }

    #[derive(ZoraParser)]
    #[allow(dead_code)]
    #[zora(
        name = "app",
        ignore_unknown_flags,
        error_prefix = "fatal:",
        annotation = "owner=platform",
        annotation = "tier=core"
    )]
    struct App {
        #[zora(help_group = "network", annotation = "kind=network")]
        host: Option<String>,
        #[zora(annotation = "kind=output")]
        json: bool,
        #[zora(subcommand)]
        commands: Features,
    }

    let command = App::command()
        .flag_group(zora::Group::new("network", "Network"))
        .configure_subcommand("run", |command| {
            command
                .flag_group(zora::Group::new("output", "Output"))
                .action(|_| Ok(()))
        });

    assert_eq!(command.error_prefix_text(), "fatal:");
    assert_eq!(
        command.annotations().get("owner").map(String::as_str),
        Some("platform")
    );
    assert_eq!(
        command.annotations().get("tier").map(String::as_str),
        Some("core")
    );

    let host = command
        .flags()
        .find(|flag| flag.name() == "host")
        .expect("host flag");
    assert_eq!(host.help_group_id(), Some("network"));
    assert_eq!(
        host.annotations().get("kind").map(String::as_str),
        Some("network")
    );
    let json = command
        .flags()
        .find(|flag| flag.name() == "json")
        .expect("json flag");
    assert_eq!(
        json.annotations().get("kind").map(String::as_str),
        Some("output")
    );

    let run = command.find_subcommand("run").expect("run subcommand");
    assert_eq!(run.error_prefix_text(), "feature:");
    assert_eq!(
        run.annotations().get("team").map(String::as_str),
        Some("infra")
    );
    let format = run
        .flags()
        .find(|flag| flag.name() == "format")
        .expect("format flag");
    assert_eq!(format.help_group_id(), Some("output"));
    assert_eq!(
        format.annotations().get("kind").map(String::as_str),
        Some("format")
    );

    assert!(matches!(
        command.try_parse_from(["app", "--unknown"]).unwrap(),
        Parsed::Help { .. }
    ));
}

#[test]
fn builds_flag_aliases_and_version_templates() {
    #[derive(ZoraParser)]
    #[allow(dead_code)]
    #[zora(
        name = "app",
        version = "1.2.3",
        version_template = "{name} release {version}"
    )]
    struct App {
        #[zora(alias = "colour", help = "Color mode")]
        color: Option<String>,
    }

    let command = App::command();
    let color = command
        .flags()
        .find(|flag| flag.name() == "color")
        .expect("color flag");
    assert_eq!(color.aliases(), ["colour"]);

    let mut output = Vec::new();
    command.render_version_to(&mut output).unwrap();
    assert_eq!(String::from_utf8(output).unwrap(), "app release 1.2.3\n");
}

#[test]
fn builds_require_equals_flags_and_hyphen_positionals() {
    #[derive(ZoraParser)]
    #[allow(dead_code)]
    #[zora(name = "app")]
    struct App {
        #[zora(require_equals, help = "Port")]
        port: Option<u16>,
        #[zora(positional, allow_hyphen_values)]
        args: Vec<String>,
    }

    let command = App::command().action(|_| Ok(()));
    command.validate().unwrap();

    match command
        .try_parse_from(["app", "--port=8080", "--unknown"])
        .unwrap()
    {
        Parsed::Run(invocation) => {
            assert_eq!(
                invocation.matches().get_one::<u16>("port").copied(),
                Some(8080)
            );
            let args: Vec<String> = invocation
                .matches()
                .get_positional_many("args")
                .iter()
                .map(|value| value.to_string_lossy().into_owned())
                .collect();
            assert_eq!(args, ["--unknown"]);
        }
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn hides_flag_details_from_derive() {
    #[derive(ZoraParser)]
    #[allow(dead_code)]
    #[zora(name = "app")]
    struct App {
        #[zora(
            help = "Mode",
            alias = "colour",
            default = "auto",
            env = "APP_MODE",
            possible_values = "auto,never",
            hide_default_value,
            hide_env,
            hide_possible_values,
            hide_aliases
        )]
        mode: Option<String>,
    }

    let command = App::command().action(|_| Ok(()));
    let mut output = Vec::new();
    command.render_help_to(&mut output).unwrap();
    let help = String::from_utf8(output).unwrap();

    assert!(help.contains("Mode"), "{help}");
    assert!(!help.contains("[default:"), "{help}");
    assert!(!help.contains("[env:"), "{help}");
    assert!(!help.contains("[possible values:"), "{help}");
    assert!(!help.contains("[aliases:"), "{help}");
}

#[test]
fn builds_overriding_flags() {
    #[derive(ZoraParser)]
    #[allow(dead_code)]
    #[zora(name = "app")]
    struct App {
        #[zora(overrides_with = "yaml")]
        json: bool,
        yaml: bool,
    }

    let command = App::command().action(|_| Ok(()));

    match command.try_parse_from(["app", "--json", "--yaml"]).unwrap() {
        Parsed::Run(invocation) => {
            assert!(!invocation.matches().get_flag("json"));
            assert!(invocation.matches().get_flag("yaml"));
        }
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn derives_flag_name_normalization() {
    #[derive(ZoraParser)]
    #[allow(dead_code)]
    #[zora(name = "app", normalize_flag_names)]
    struct App {
        output_dir: bool,
    }

    let command = App::command().action(|_| Ok(()));

    match command.try_parse_from(["app", "--output_dir"]).unwrap() {
        Parsed::Run(invocation) => assert!(invocation.matches().get_flag("output-dir")),
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn derives_external_subcommands_and_traversal() {
    #[derive(ZoraParser)]
    #[allow(dead_code)]
    #[zora(
        name = "app",
        allow_external_subcommands,
        traverse_children,
        normalize_flag_names
    )]
    struct App {
        #[zora(skip)]
        marker: (),
    }

    let command = App::command().action(|_| Ok(()));

    match command
        .try_parse_from(["app", "plugin", "--foo", "bar"])
        .unwrap()
    {
        Parsed::Run(invocation) => {
            let (name, args) = invocation.matches().external_subcommand().unwrap();
            assert_eq!(name, "plugin");
            assert_eq!(
                args.iter()
                    .map(|arg| arg.to_string_lossy().into_owned())
                    .collect::<Vec<_>>(),
                ["--foo", "bar"]
            );
        }
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn derived_tree_runs_after_attaching_actions() {
    let command = App::command()
        .configure_subcommand("serve", |command| command.action(|_| Ok(())))
        .configure_subcommand("status", |command| command.action(|_| Ok(())))
        .configure_subcommand("start-server", |command| command.action(|_| Ok(())));
    command.validate().unwrap();

    let invocation = match command
        .try_parse_from(["app", "serve", "--port", "9000"])
        .unwrap()
    {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    };

    assert_eq!(
        invocation.matches().get_one::<u16>("port").copied(),
        Some(9000)
    );
    let _ = command.execute(invocation).unwrap();
}

#[test]
fn derived_leaf_runs_with_attached_action() {
    #[derive(ZoraParser)]
    #[allow(dead_code)]
    #[zora(name = "leaf", about = "Leaf command")]
    struct Leaf {
        #[zora(short = 'v')]
        verbose: bool,
        #[zora(positional)]
        file: String,
    }

    let command = Leaf::command().action(|_| Ok(()));
    command.validate().unwrap();

    let invocation = match command
        .try_parse_from(["leaf", "--verbose", "input"])
        .unwrap()
    {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    };

    assert!(invocation.matches().get_flag("verbose"));
    assert_eq!(
        invocation
            .matches()
            .get_positional("file")
            .map(|value| value.to_string_lossy().into_owned()),
        Some("input".to_owned())
    );
}
