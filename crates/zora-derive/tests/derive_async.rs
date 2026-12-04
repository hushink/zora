use std::future::Future;
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

use zora::{BoxFuture, Outcome};
use zora_derive::{ZoraParser, ZoraSubcommand};

static RUNS: AtomicUsize = AtomicUsize::new(0);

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
