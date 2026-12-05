#![cfg(feature = "async")]

mod common;

use std::future::Future;
use std::io::Write;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use common::SharedBuffer;
use zora::{Command, boxed_future};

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
fn async_ctx_writes_to_injected_writers() {
    let command = Command::new("app").action_async(|ctx| {
        writeln!(ctx.out(), "async out").unwrap();
        writeln!(ctx.err(), "async err").unwrap();
        boxed_future(async { Ok(()) })
    });

    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    block_on(command.run_async_with_io(["app"], out.clone(), err.clone()));

    assert_eq!(out.contents(), "async out\n");
    assert_eq!(err.contents(), "async err\n");
}
