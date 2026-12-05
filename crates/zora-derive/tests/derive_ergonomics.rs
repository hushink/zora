use zora::{Command, Parsed};
use zora_derive::ZoraParser;

fn noop(_: &zora::Ctx<'_>) -> zora::Result<()> {
    Ok(())
}

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app", action = "noop")]
struct Tags {
    #[zora(value_delimiter = ',')]
    tags: Vec<String>,
}

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "legacy", action = "noop", deprecated = "use app")]
struct Legacy {
    #[zora(deprecated = "use --new")]
    old: Option<String>,
}

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "common")]
struct Common {
    #[zora(short = 'v')]
    verbose: bool,
    #[zora(env = "ZORA_FLATTEN_TOKEN")]
    token: Option<String>,
}

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app", action = "noop")]
struct App {
    #[zora(flatten)]
    common: Common,
    #[zora(positional)]
    file: Option<String>,
}

fn parsed(command: &Command, args: &[&str]) -> zora::Invocation {
    match command.try_parse_from(args.iter().copied()).unwrap() {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn derives_value_delimiter() {
    let invocation = parsed(&Tags::command(), &["app", "--tags", "a,b,c"]);

    let values: Vec<&str> = invocation
        .matches()
        .get_many::<String>("tags")
        .map(String::as_str)
        .collect();

    assert_eq!(values, ["a", "b", "c"]);
}

#[test]
fn derives_deprecated_metadata() {
    let command = Legacy::command();
    assert!(command.is_deprecated());

    let old = command
        .flags()
        .find(|flag| flag.name() == "old")
        .expect("old flag");
    assert!(old.is_deprecated());
}

#[test]
fn flattens_struct_fields() {
    let command = App::command();

    assert!(command.flags().any(|flag| flag.name() == "verbose"));
    assert_eq!(
        command
            .flags()
            .find(|flag| flag.name() == "token")
            .and_then(|flag| flag.env_var()),
        Some("ZORA_FLATTEN_TOKEN")
    );
    assert!(
        command
            .positionals()
            .iter()
            .any(|positional| positional.name() == "file")
    );

    let invocation = parsed(&command, &["app", "--verbose", "--token", "t", "file.txt"]);

    assert!(invocation.matches().get_flag("verbose"));
    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("token")
            .map(String::as_str),
        Some("t")
    );
    assert_eq!(
        invocation.matches().get_positional("file"),
        Some(std::ffi::OsStr::new("file.txt"))
    );
}
