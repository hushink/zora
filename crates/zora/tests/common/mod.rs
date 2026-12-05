#![allow(dead_code)]

use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use zora::{Command, ExitCode};

#[derive(Clone, Default)]
pub struct SharedBuffer(Arc<Mutex<Vec<u8>>>);

impl SharedBuffer {
    pub fn contents(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }

    pub fn is_empty(&self) -> bool {
        self.0.lock().unwrap().is_empty()
    }
}

impl Write for SharedBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn run(command: &Command, args: &[&str]) -> (ExitCode, String, String) {
    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let code = command.run_with_io(args.iter().copied(), out.clone(), err.clone());
    (code, out.contents(), err.contents())
}
