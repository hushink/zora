use tempfile::tempdir;
use zora::{Command, Flag, ValueParser};
use zora_doc::{
    ManOptions, write_man_tree, write_man_tree_nested, write_man_tree_with_options,
    write_markdown_tree, write_markdown_tree_nested,
};

#[test]
fn writes_man_tree_with_custom_section() {
    let directory = tempdir().unwrap();

    let written =
        write_man_tree_with_options(&demo(), directory.path(), &ManOptions::new().section("8"))
            .unwrap();

    let root = written
        .iter()
        .find(|path| path.ends_with("app.8"))
        .expect("app.8");
    let page = std::fs::read_to_string(root).unwrap();

    assert!(page.starts_with(".TH APP 8\n"), "{page}");
}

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

fn colliding_demo() -> Command {
    Command::new("app")
        .persistent_flag(
            Flag::new("verbose", ValueParser::bool())
                .short('v')
                .help("Verbose output"),
        )
        .subcommand(
            Command::new("remote")
                .subcommand(Command::new("add").action(|_| Ok(())))
                .action(|_| Ok(())),
        )
        .subcommand(
            Command::new("branch")
                .subcommand(Command::new("add").action(|_| Ok(())))
                .action(|_| Ok(())),
        )
        .action(|_| Ok(()))
}

#[test]
fn writes_nested_markdown_tree_without_name_collisions() {
    let directory = tempdir().unwrap();
    let written = write_markdown_tree_nested(&colliding_demo(), directory.path()).unwrap();

    assert_eq!(written.len(), 5);
    assert!(directory.path().join("app.md").exists());
    assert!(directory.path().join("remote.md").exists());
    assert!(directory.path().join("branch.md").exists());
    assert!(directory.path().join("remote/add.md").exists());
    assert!(directory.path().join("branch/add.md").exists());
    assert!(!directory.path().join("add.md").exists());

    let remote = std::fs::read_to_string(directory.path().join("remote.md")).unwrap();
    assert!(remote.contains("(remote/add.md)"), "{remote}");

    let branch = std::fs::read_to_string(directory.path().join("branch.md")).unwrap();
    assert!(branch.contains("(branch/add.md)"), "{branch}");

    let add = std::fs::read_to_string(directory.path().join("remote/add.md")).unwrap();
    assert!(add.contains("## Global Flags"), "{add}");
    assert!(add.contains("--verbose"), "{add}");
}

#[test]
fn writes_subcommand_pages_with_full_usage_paths() {
    let directory = tempdir().unwrap();
    write_markdown_tree(&demo(), directory.path()).unwrap();

    let serve = std::fs::read_to_string(directory.path().join("serve.md")).unwrap();
    assert!(serve.contains("app serve [flags]"), "{serve}");
}

#[test]
fn writes_subcommand_man_pages_with_full_usage_paths() {
    let directory = tempdir().unwrap();
    write_man_tree(&demo(), directory.path()).unwrap();

    let serve = std::fs::read_to_string(directory.path().join("serve.1")).unwrap();
    assert!(serve.contains(".B app"), "{serve}");
    assert!(serve.contains("serve [flags]"), "{serve}");
}

#[test]
fn writes_nested_pages_with_full_usage_paths() {
    let directory = tempdir().unwrap();
    write_markdown_tree_nested(&colliding_demo(), directory.path()).unwrap();
    write_man_tree_nested(&colliding_demo(), directory.path()).unwrap();

    let add = std::fs::read_to_string(directory.path().join("remote/add.md")).unwrap();
    assert!(add.contains("app remote add [flags]"), "{add}");

    let add_man = std::fs::read_to_string(directory.path().join("remote/add.1")).unwrap();
    assert!(add_man.contains(".B app"), "{add_man}");
    assert!(add_man.contains("remote add [flags]"), "{add_man}");
}

#[test]
fn writes_nested_man_tree_without_name_collisions() {
    let directory = tempdir().unwrap();
    let written = write_man_tree_nested(&colliding_demo(), directory.path()).unwrap();

    assert_eq!(written.len(), 5);
    assert!(directory.path().join("app.1").exists());
    assert!(directory.path().join("remote.1").exists());
    assert!(directory.path().join("branch.1").exists());
    assert!(directory.path().join("remote/add.1").exists());
    assert!(directory.path().join("branch/add.1").exists());
    assert!(!directory.path().join("add.1").exists());
}
