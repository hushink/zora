use tempfile::tempdir;
use zora::{Command, Flag, ValueParser};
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

fn inherited_demo() -> Command {
    Command::new("app")
        .persistent_flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .subcommand(
            Command::new("remote")
                .persistent_flag(Flag::new("dry-run", ValueParser::bool()).help("Dry run"))
                .subcommand(Command::new("add").action(|_| Ok(())))
                .action(|_| Ok(())),
        )
        .action(|_| Ok(()))
}

#[test]
fn writes_inherited_persistent_flags_to_subcommand_pages() {
    let directory = tempdir().unwrap();
    write_markdown_tree(&inherited_demo(), directory.path()).unwrap();

    let app = std::fs::read_to_string(directory.path().join("app.md")).unwrap();
    assert!(!app.contains("Global Flags"), "{app}");

    let remote = std::fs::read_to_string(directory.path().join("remote.md")).unwrap();
    assert!(remote.contains("## Flags"), "{remote}");
    assert!(remote.contains("--dry-run"), "{remote}");
    let (_, remote_global) = remote
        .split_once("## Global Flags")
        .expect("remote global flags section");
    assert!(remote_global.contains("--verbose"), "{remote}");
    assert!(!remote_global.contains("--dry-run"), "{remote}");

    let add = std::fs::read_to_string(directory.path().join("add.md")).unwrap();
    assert!(add.contains("## Global Flags"), "{add}");
    assert!(add.contains("--verbose"), "{add}");
    assert!(add.contains("--dry-run"), "{add}");
}
