#![cfg(feature = "async")]

use std::future::Future;
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use zora::{Command, Error, Outcome, boxed_future};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut context = Context::from_waker(Waker::noop());
    let mut future = pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

#[test]
fn async_action_runs() {
    let ran = Arc::new(Mutex::new(false));
    let flag = Arc::clone(&ran);
    let command = Command::new("app").action_async(move |_| {
        let flag = Arc::clone(&flag);
        boxed_future(async move {
            *flag.lock().unwrap() = true;
            Ok(())
        })
    });

    match block_on(command.try_run_async_from(["app"])).unwrap() {
        Outcome::Success => {}
        other => panic!("expected success, got {other:?}"),
    }
    assert!(*ran.lock().unwrap());
}

#[test]
fn sync_action_runs_before_async_action() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let sync_log = Arc::clone(&log);
    let async_log = Arc::clone(&log);
    let command = Command::new("app")
        .action(move |_| {
            sync_log.lock().unwrap().push("sync");
            Ok(())
        })
        .action_async(move |_| {
            let log = Arc::clone(&async_log);
            boxed_future(async move {
                log.lock().unwrap().push("async");
                Ok(())
            })
        });

    block_on(command.try_run_async_from(["app"])).unwrap();

    assert_eq!(*log.lock().unwrap(), ["sync", "async"]);
}

#[test]
fn hooks_run_in_sync_then_async_order() {
    let log = Arc::new(Mutex::new(Vec::new()));
    let pre_sync = Arc::clone(&log);
    let pre_async = Arc::clone(&log);
    let action = Arc::clone(&log);
    let post_sync = Arc::clone(&log);
    let command = Command::new("app")
        .pre_run(move |_| {
            pre_sync.lock().unwrap().push("pre:sync");
            Ok(())
        })
        .pre_run_async(move |_| {
            let log = Arc::clone(&pre_async);
            boxed_future(async move {
                log.lock().unwrap().push("pre:async");
                Ok(())
            })
        })
        .action(move |_| {
            action.lock().unwrap().push("action");
            Ok(())
        })
        .post_run(move |_| {
            post_sync.lock().unwrap().push("post:sync");
            Ok(())
        });

    block_on(command.try_run_async_from(["app"])).unwrap();

    assert_eq!(
        *log.lock().unwrap(),
        ["pre:sync", "pre:async", "action", "post:sync"]
    );
}

#[test]
fn sync_runner_rejects_async_commands() {
    let ran = Arc::new(Mutex::new(false));
    let flag = Arc::clone(&ran);
    let command = Command::new("app")
        .action(move |_| {
            *flag.lock().unwrap() = true;
            Ok(())
        })
        .action_async(|_| boxed_future(async { Ok(()) }));

    let error = command.try_run_from(["app"]).unwrap_err();

    assert!(error.to_string().contains("async"), "{error}");
    assert_eq!(error.exit_code().code(), 1);
    assert!(!*ran.lock().unwrap());
}

#[test]
fn async_runner_reports_subcommand_version() {
    let command = Command::new("app")
        .version("1.0")
        .subcommand(Command::new("serve").version("2.0").action(|_| Ok(())));

    let outcome = block_on(command.try_run_async_from(["app", "serve", "--version"])).unwrap();

    assert_eq!(
        outcome,
        Outcome::VersionForPath {
            path: vec!["app".to_owned(), "serve".to_owned()],
        }
    );
}

#[test]
fn async_runner_handles_pure_sync_trees() {
    let ran = Arc::new(Mutex::new(false));
    let flag = Arc::clone(&ran);
    let command = Command::new("app").action(move |_| {
        *flag.lock().unwrap() = true;
        Ok(())
    });

    block_on(command.try_run_async_from(["app"])).unwrap();

    assert!(*ran.lock().unwrap());
}

#[test]
fn async_error_short_circuits_action() {
    let ran = Arc::new(Mutex::new(false));
    let flag = Arc::clone(&ran);
    let command = Command::new("app")
        .pre_run_async(|_| boxed_future(async { Err(Error::Runtime("stop".to_string().into())) }))
        .action_async(move |_| {
            let flag = Arc::clone(&flag);
            boxed_future(async move {
                *flag.lock().unwrap() = true;
                Ok(())
            })
        });

    let error = block_on(command.try_run_async_from(["app"])).unwrap_err();

    assert!(error.to_string().contains("stop"), "{error}");
    assert!(!*ran.lock().unwrap());
}
