#![allow(dead_code)]

use zora_derive::ZoraParser;

struct Inner;

#[derive(ZoraParser)]
struct App {
    #[zora(flatten, help = "not allowed")]
    inner: Inner,
}

fn main() {}
