use zora_derive::ZoraParser;

#[derive(ZoraParser)]
#[allow(dead_code)]
#[zora(name = "app")]
struct App {
    #[zora(env = "ZORA_TEST_ENV")]
    token: String,
}

#[test]
fn derives_env_var() {
    let command = App::command();
    let flag = command
        .flags()
        .find(|flag| flag.name() == "token")
        .expect("token flag");

    assert_eq!(flag.env_var(), Some("ZORA_TEST_ENV"));
}
