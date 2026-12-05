#![allow(dead_code)]

use zora_derive::ZoraParser;

#[derive(ZoraParser)]
struct App {
    #[zora(allow_hyphen_values)]
    pattern: Option<String>,
}

fn main() {}
