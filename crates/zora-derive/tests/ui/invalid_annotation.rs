#![allow(dead_code)]

use zora_derive::ZoraParser;

#[derive(ZoraParser)]
#[zora(annotation = "missing-equals")]
struct App {
    verbose: bool,
}

fn main() {}
