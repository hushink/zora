use std::future::Future;
use std::pin::pin;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

use zora::{BoxFuture, Outcome};
use zora_derive::{ZoraParser, ZoraSubcommand};

static RUNS: AtomicUsize = AtomicUsize::new(0);
static HOOKS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(
    name = "hooks",
    persistent_pre_run_async = "persistent_pre",
    pre_run_async = "pre",
    action_async = "action",
    post_run_async = "post",
    persistent_post_run_async = "persistent_post"
)]
struct Hooks {}

fn persistent_pre<'a>(_ctx: &'a zora::Ctx<'a>) -> BoxFuture<'a, zora::Result<()>> {
    zora::boxed_future(async {
        HOOKS.lock().unwrap().push("persistent_pre");
        Ok(())
    })
}

fn pre<'a>(_ctx: &'a zora::Ctx<'a>) -> BoxFuture<'a, zora::Result<()>> {
    zora::boxed_future(async {
        HOOKS.lock().unwrap().push("pre");
        Ok(())
    })
}

fn action<'a>(_ctx: &'a zora::Ctx<'a>) -> BoxFuture<'a, zora::Result<()>> {
    zora::boxed_future(async {
        HOOKS.lock().unwrap().push("action");
        Ok(())
    })
}

fn post<'a>(_ctx: &'a zora::Ctx<'a>) -> BoxFuture<'a, zora::Result<()>> {
    zora::boxed_future(async {
        HOOKS.lock().unwrap().push("post");
        Ok(())
    })
}

fn persistent_post<'a>(_ctx: &'a zora::Ctx<'a>) -> BoxFuture<'a, zora::Result<()>> {
    zora::boxed_future(async {
        HOOKS.lock().unwrap().push("persistent_post");
        Ok(())
    })
}

#[test]
fn attaches_async_hooks_from_attributes() {
    let command = Hooks::command();
    command.validate().unwrap();

    match block_on(command.try_run_async_from(["hooks"])).unwrap() {
        Outcome::Success => {}
        other => panic!("expected success, got {other:?}"),
    }

    assert_eq!(
        *HOOKS.lock().unwrap(),
        ["persistent_pre", "pre", "action", "post", "persistent_post"]
    );
}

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

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app", action_async = "root_action")]
struct App {
    #[zora(subcommand)]
    commands: Commands,
}

fn root_action<'a>(_ctx: &'a zora::Ctx<'a>) -> BoxFuture<'a, zora::Result<()>> {
    zora::boxed_future(async {
        RUNS.fetch_add(1, Ordering::SeqCst);
        Ok(())
    })
}

#[derive(ZoraSubcommand)]
#[allow(dead_code)]
enum Commands {
    #[zora(about = "Serve", action_async = "serve_action")]
    Serve,
}

fn serve_action<'a>(_ctx: &'a zora::Ctx<'a>) -> BoxFuture<'a, zora::Result<()>> {
    zora::boxed_future(async {
        RUNS.fetch_add(1, Ordering::SeqCst);
        Ok(())
    })
}

#[test]
fn attaches_async_actions_from_attributes() {
    let command = App::command();
    command.validate().unwrap();

    match block_on(command.try_run_async_from(["app", "serve"])).unwrap() {
        Outcome::Success => {}
        other => panic!("expected success, got {other:?}"),
    }
    match block_on(command.try_run_async_from(["app"])).unwrap() {
        Outcome::Success => {}
        other => panic!("expected success, got {other:?}"),
    }

    assert_eq!(RUNS.load(Ordering::SeqCst), 2);
}
