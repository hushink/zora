use std::sync::{Arc, Mutex};

use zora::{Command, Ctx, Error, Flag, Invocation, Parsed, ValueParser};

type Seen = Arc<Mutex<Option<(String, Option<u32>)>>>;

fn expect_run(parsed: Parsed) -> Invocation {
    match parsed {
        Parsed::Run(invocation) => invocation,
        other => panic!("expected a runnable invocation, got {other:?}"),
    }
}

fn record(
    log: &Arc<Mutex<Vec<&'static str>>>,
    message: &'static str,
) -> impl for<'a, 'b> Fn(&'a Ctx<'b>) -> zora::Result<()> + use<> {
    let log = Arc::clone(log);
    move |_| {
        log.lock().unwrap().push(message);
        Ok(())
    }
}

#[test]
fn executes_action() {
    let ran = Arc::new(Mutex::new(false));
    let flag = Arc::clone(&ran);
    let command = Command::new("app").action(move |_| {
        *flag.lock().unwrap() = true;
        Ok(())
    });

    let invocation = expect_run(command.try_parse_from(["app"]).unwrap());
    let _ = command.execute(invocation).unwrap();

    assert!(*ran.lock().unwrap());
}

#[test]
fn passes_context_to_action() {
    let seen: Seen = Arc::new(Mutex::new(None));
    let sink = Arc::clone(&seen);
    let command = Command::new("app").subcommand(
        Command::new("serve")
            .flag(Flag::new("port", ValueParser::u32()))
            .action(move |context| {
                *sink.lock().unwrap() = Some((
                    context.path.join(" "),
                    context.matches.get_one::<u32>("port").copied(),
                ));
                Ok(())
            }),
    );

    let invocation = expect_run(
        command
            .try_parse_from(["app", "serve", "--port", "8080"])
            .unwrap(),
    );
    let _ = command.execute(invocation).unwrap();

    assert_eq!(
        seen.lock().unwrap().as_ref(),
        Some(&("app serve".to_owned(), Some(8080)))
    );
}

#[test]
fn hooks_run_in_lifecycle_order() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let command = Command::new("app")
        .persistent_pre_run(record(&log, "root:persistent_pre"))
        .persistent_post_run(record(&log, "root:persistent_post"))
        .subcommand(
            Command::new("serve")
                .persistent_pre_run(record(&log, "serve:persistent_pre"))
                .persistent_post_run(record(&log, "serve:persistent_post"))
                .pre_run(record(&log, "serve:pre"))
                .post_run(record(&log, "serve:post"))
                .action(record(&log, "serve:action")),
        );

    let invocation = expect_run(command.try_parse_from(["app", "serve"]).unwrap());
    let _ = command.execute(invocation).unwrap();

    assert_eq!(
        *log.lock().unwrap(),
        [
            "root:persistent_pre",
            "serve:persistent_pre",
            "serve:pre",
            "serve:action",
            "serve:post",
            "serve:persistent_post",
            "root:persistent_post",
        ]
    );
}

#[test]
fn hook_error_short_circuits_action() {
    let ran = Arc::new(Mutex::new(false));
    let flag = Arc::clone(&ran);
    let command = Command::new("app")
        .pre_run(|_| Err(Error::Runtime("stop".to_string().into())))
        .action(move |_| {
            *flag.lock().unwrap() = true;
            Ok(())
        });

    let invocation = expect_run(command.try_parse_from(["app"]).unwrap());
    let error = command.execute(invocation).unwrap_err();

    assert!(error.to_string().contains("stop"), "{error}");
    assert!(!*ran.lock().unwrap());
}

#[test]
fn post_hooks_do_not_run_after_action_error() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let command = Command::new("app")
        .post_run(record(&log, "post"))
        .action(|_| Err(Error::Runtime("boom".to_string().into())));

    let invocation = expect_run(command.try_parse_from(["app"]).unwrap());
    let error = command.execute(invocation).unwrap_err();

    assert!(error.to_string().contains("boom"), "{error}");
    assert!(log.lock().unwrap().is_empty());
}
