use std::sync::Mutex;

use zora::{Command, Flag, Parsed, ValueParser, ValueSource};

static ENV_LOCK: Mutex<()> = Mutex::new(());

struct EnvGuard(&'static str);

impl Drop for EnvGuard {
    fn drop(&mut self) {
        // SAFETY: environment access is serialized by ENV_LOCK.
        unsafe {
            std::env::remove_var(self.0);
        }
    }
}

fn set_env(name: &'static str, value: &str) -> EnvGuard {
    // SAFETY: environment access is serialized by ENV_LOCK.
    unsafe {
        std::env::set_var(name, value);
    }
    EnvGuard(name)
}

fn parsed(command: &Command, args: &[&str]) -> zora::Invocation {
    match command.try_parse_from(args.iter().copied()).unwrap() {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

#[test]
fn env_value_is_used_when_flag_is_absent() {
    let _lock = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let _guard = set_env("ZORA_TEST_ENV_VALUE", "from-env");

    let command = Command::new("app")
        .flag(Flag::new("token", ValueParser::string()).env("ZORA_TEST_ENV_VALUE"))
        .action(|_| Ok(()));

    let invocation = parsed(&command, &["app"]);

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("token")
            .map(String::as_str),
        Some("from-env")
    );
    assert_eq!(
        invocation.matches().value_source("token"),
        Some(ValueSource::Env)
    );
}

#[test]
fn command_line_overrides_env() {
    let _lock = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let _guard = set_env("ZORA_TEST_ENV_CLI", "from-env");

    let command = Command::new("app")
        .flag(Flag::new("token", ValueParser::string()).env("ZORA_TEST_ENV_CLI"))
        .action(|_| Ok(()));

    let invocation = parsed(&command, &["app", "--token", "from-cli"]);

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("token")
            .map(String::as_str),
        Some("from-cli")
    );
    assert_eq!(
        invocation.matches().value_source("token"),
        Some(ValueSource::CommandLine)
    );
}

#[test]
fn env_overrides_default() {
    let _lock = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let _guard = set_env("ZORA_TEST_ENV_DEFAULT", "from-env");

    let command = Command::new("app")
        .flag(
            Flag::new("token", ValueParser::string())
                .env("ZORA_TEST_ENV_DEFAULT")
                .default_value("from-default"),
        )
        .action(|_| Ok(()));

    let invocation = parsed(&command, &["app"]);

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("token")
            .map(String::as_str),
        Some("from-env")
    );
    assert_eq!(
        invocation.matches().value_source("token"),
        Some(ValueSource::Env)
    );
}

#[test]
fn env_sets_boolean_flags() {
    let _lock = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let _guard = set_env("ZORA_TEST_ENV_BOOL", "1");

    let command = Command::new("app")
        .flag(Flag::new("verbose", ValueParser::bool()).env("ZORA_TEST_ENV_BOOL"))
        .action(|_| Ok(()));

    let invocation = parsed(&command, &["app"]);

    assert!(invocation.matches().get_flag("verbose"));
    assert_eq!(
        invocation.matches().value_source("verbose"),
        Some(ValueSource::Env)
    );
}

#[test]
fn invalid_env_value_is_a_usage_error() {
    let _lock = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let _guard = set_env("ZORA_TEST_ENV_INVALID", "nope");

    let command = Command::new("app")
        .flag(Flag::new("port", ValueParser::u16()).env("ZORA_TEST_ENV_INVALID"))
        .action(|_| Ok(()));

    let error = command.try_parse_from(["app"]).unwrap_err();

    assert!(error.to_string().contains("invalid value"), "{error}");
}

#[test]
fn env_satisfies_required_flag() {
    let _lock = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let _guard = set_env("ZORA_TEST_ENV_REQUIRED", "from-env");

    let command = Command::new("app")
        .flag(
            Flag::new("token", ValueParser::string())
                .required()
                .env("ZORA_TEST_ENV_REQUIRED"),
        )
        .action(|_| Ok(()));

    let invocation = parsed(&command, &["app"]);

    assert_eq!(
        invocation
            .matches()
            .get_one::<String>("token")
            .map(String::as_str),
        Some("from-env")
    );
}

#[test]
fn help_shows_env_var() {
    let _lock = ENV_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());

    let command = Command::new("app").flag(
        Flag::new("token", ValueParser::string())
            .env("ZORA_TEST_ENV_HELP")
            .help("API token"),
    );

    let mut help = Vec::new();
    command.render_help_to(&mut help).unwrap();
    let help = String::from_utf8(help).unwrap();

    assert!(help.contains("[env: ZORA_TEST_ENV_HELP]"), "{help}");
}
