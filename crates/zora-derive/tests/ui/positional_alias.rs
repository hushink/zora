#![allow(dead_code)]

use zora_derive::ZoraParser;

#[derive(ZoraParser)]
struct App {
    #[zora(positional, alias = "file-alias")]
    file: String,
}

fn main() {}
