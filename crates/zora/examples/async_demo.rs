use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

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

fn main() -> zora::ExitCode {
    let command = Command::new("async-demo")
        .about("Async handler demo")
        .action_async(|_| {
            boxed_future(async {
                println!("hello from an async handler");
                Ok(())
            })
        });

    block_on(command.run_async())
}
