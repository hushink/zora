use tempfile::tempdir;
use zora::Command;
use zora_doc::{write_man_tree, write_markdown_tree};

fn demo() -> Command {
    Command::new("app")
        .about("Demo application")
        .subcommand(
            Command::new("serve")
                .about("Start the server")
                .action(|_| Ok(())),
        )
        .subcommand(
            Command::new("secret")
                .about("Hidden command")
                .hidden()
                .action(|_| Ok(())),
        )
        .action(|_| Ok(()))
}

#[test]
fn writes_markdown_tree() {
    let directory = tempdir().unwrap();
    let written = write_markdown_tree(&demo(), directory.path()).unwrap();

    assert_eq!(written.len(), 2);
    assert!(directory.path().join("app.md").exists());
    assert!(directory.path().join("serve.md").exists());
    assert!(!directory.path().join("secret.md").exists());

    let app = std::fs::read_to_string(directory.path().join("app.md")).unwrap();
    assert!(app.contains("(serve.md)"), "{app}");
}

#[test]
fn writes_man_tree() {
    let directory = tempdir().unwrap();
    let written = write_man_tree(&demo(), directory.path()).unwrap();

    assert_eq!(written.len(), 2);
    assert!(directory.path().join("app.1").exists());
    assert!(directory.path().join("serve.1").exists());
    assert!(!directory.path().join("secret.1").exists());
}
