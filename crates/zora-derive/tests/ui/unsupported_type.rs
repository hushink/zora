#![allow(dead_code)]

use std::time::Duration;

use zora_derive::ZoraParser;

#[derive(ZoraParser)]
struct App {
    value: Duration,
}

fn main() {}
