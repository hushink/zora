#![allow(dead_code)]

use zora_derive::ZoraSubcommand;

#[derive(ZoraSubcommand)]
enum Commands {
    Serve(String),
}

fn main() {}
