use std::io::{self, Read, Write};
use std::sync::{Mutex, MutexGuard};

use crate::Matches;

pub(crate) struct Io {
    out: Mutex<Box<dyn Write + Send>>,
    err: Mutex<Box<dyn Write + Send>>,
    input: Mutex<Box<dyn Read + Send>>,
}

impl Io {
    pub(crate) fn new<R, W, E>(input: R, out: W, err: E) -> Self
    where
        R: Read + Send + 'static,
        W: Write + Send + 'static,
        E: Write + Send + 'static,
    {
        Self {
            out: Mutex::new(Box::new(out)),
            err: Mutex::new(Box::new(err)),
            input: Mutex::new(Box::new(input)),
        }
    }

    pub(crate) fn empty() -> Self {
        Self::new(std::io::empty(), std::io::sink(), std::io::sink())
    }

    pub(crate) fn process() -> Self {
        Self::new(std::io::stdin(), std::io::stdout(), std::io::stderr())
    }

    pub(crate) fn out(&self) -> MutexGuard<'_, Box<dyn Write + Send>> {
        lock(&self.out)
    }

    pub(crate) fn err(&self) -> MutexGuard<'_, Box<dyn Write + Send>> {
        lock(&self.err)
    }

    pub(crate) fn input(&self) -> MutexGuard<'_, Box<dyn Read + Send>> {
        lock(&self.input)
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The execution context passed to command handlers.
pub struct Ctx<'a> {
    /// The command path from the root command to the executing command.
    pub path: &'a [String],
    /// The parsed command-line values for the executing command.
    pub matches: &'a Matches,
    pub(crate) io: &'a Io,
}

impl<'a> Ctx<'a> {
    pub(crate) fn new(path: &'a [String], matches: &'a Matches, io: &'a Io) -> Self {
        Self { path, matches, io }
    }

    /// Returns the name of the executing command.
    pub fn command_name(&self) -> &'a str {
        self.path.last().map(String::as_str).unwrap_or("")
    }

    /// Returns a writer for standard output.
    pub fn out(&self) -> CtxWriter<'_> {
        CtxWriter {
            guard: self.io.out(),
        }
    }

    /// Returns a writer for standard error.
    pub fn err(&self) -> CtxWriter<'_> {
        CtxWriter {
            guard: self.io.err(),
        }
    }

    /// Returns a reader for standard input.
    pub fn input(&self) -> CtxReader<'_> {
        CtxReader {
            guard: self.io.input(),
        }
    }
}

/// A writer borrowed from the execution context.
pub struct CtxWriter<'a> {
    guard: MutexGuard<'a, Box<dyn Write + Send>>,
}

impl Write for CtxWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.guard.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.guard.flush()
    }
}

/// A reader borrowed from the execution context.
pub struct CtxReader<'a> {
    guard: MutexGuard<'a, Box<dyn Read + Send>>,
}

impl Read for CtxReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.guard.read(buf)
    }
}
