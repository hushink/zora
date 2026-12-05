#![allow(dead_code)]

use std::collections::HashMap;

use zora_derive::ZoraParser;

#[derive(ZoraParser)]
struct App {
    value: HashMap<String, String>,
}

fn main() {}
