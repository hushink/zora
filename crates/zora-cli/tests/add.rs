use std::fs;

use tempfile::tempdir;
use zora_cli::{AddOptions, NewOptions, add_command, add_command_path, create_project};

fn scaffold(name: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let parent = tempdir().unwrap();
    let project = create_project(name, parent.path(), &NewOptions::default()).unwrap();
    (parent, project)
}

#[test]
fn adds_root_command_to_derive_project() {
    let (_parent, project) = scaffold("demo-app");

    let path = add_command(
        "deploy",
        &project,
        &AddOptions {
            about: Some("Deploy application".to_owned()),
        },
    )
    .unwrap();

    assert_eq!(path, project.join("src/main.rs"));
    let main = fs::read_to_string(&path).unwrap();
    assert!(main.contains("// zora:add-commands"), "{main}");
    assert!(main.contains("zora::Command::new(\"deploy\")"), "{main}");
    assert!(main.contains(".about(\"Deploy application\")"), "{main}");
    assert!(main.contains(".action(|_ctx|"), "{main}");
    assert!(main.contains("println!(\"deploy\");"), "{main}");
}

#[test]
fn adds_root_command_to_builder_project() {
    let parent = tempdir().unwrap();
    let project = create_project(
        "builder-app",
        parent.path(),
        &NewOptions {
            builder: true,
            git: false,
        },
    )
    .unwrap();

    add_command("deploy", &project, &AddOptions::default()).unwrap();

    let main = fs::read_to_string(project.join("src/main.rs")).unwrap();
    assert!(main.contains("zora::Command::new(\"deploy\")"), "{main}");
    assert!(main.contains(".about(\"deploy command\")"), "{main}");
}

#[test]
fn adds_nested_command_under_a_parent() {
    let (_parent, project) = scaffold("demo-app");
    add_command("deploy", &project, &AddOptions::default()).unwrap();

    let path = add_command_path(
        &["deploy".to_owned(), "status".to_owned()],
        &project,
        &AddOptions {
            about: Some("Show deployment status".to_owned()),
        },
    )
    .unwrap();

    assert_eq!(path, project.join("src/main.rs"));
    let main = fs::read_to_string(&path).unwrap();
    assert!(
        main.contains(".configure_subcommand(\"deploy\", |command| {"),
        "{main}"
    );
    assert!(main.contains(".subcommand("), "{main}");
    assert!(main.contains("zora::Command::new(\"status\")"), "{main}");
    assert!(
        main.contains(".about(\"Show deployment status\")"),
        "{main}"
    );

    let parent = main.find("zora::Command::new(\"deploy\")").unwrap();
    let configure = main.find(".configure_subcommand(\"deploy\"").unwrap();
    assert!(parent < configure, "{main}");
}

#[test]
fn adds_deeply_nested_command_path() {
    let (_parent, project) = scaffold("demo-app");
    add_command("one", &project, &AddOptions::default()).unwrap();
    add_command_path(
        &["one".to_owned(), "two".to_owned()],
        &project,
        &AddOptions::default(),
    )
    .unwrap();

    add_command_path(
        &["one".to_owned(), "two".to_owned(), "three".to_owned()],
        &project,
        &AddOptions {
            about: Some("Leaf command".to_owned()),
        },
    )
    .unwrap();

    let main = fs::read_to_string(project.join("src/main.rs")).unwrap();
    assert!(
        main.contains(".configure_subcommand(\"one\", |command| {"),
        "{main}"
    );
    assert!(
        main.contains(".configure_subcommand(\"two\", |command| {"),
        "{main}"
    );
    assert!(main.contains("zora::Command::new(\"three\")"), "{main}");
    assert!(main.contains(".about(\"Leaf command\")"), "{main}");

    let one = main.find("zora::Command::new(\"one\")").unwrap();
    let configure_one = main.find(".configure_subcommand(\"one\"").unwrap();
    let two = main.find("zora::Command::new(\"two\")").unwrap();
    let configure_two = main.find(".configure_subcommand(\"two\"").unwrap();
    let three = main.find("zora::Command::new(\"three\")").unwrap();
    assert!(
        one < configure_one && configure_one < two && two < configure_two && configure_two < three,
        "{main}"
    );
}

#[test]
fn rejects_duplicate_added_commands() {
    let (_parent, project) = scaffold("demo-app");
    add_command("deploy", &project, &AddOptions::default()).unwrap();

    let error = add_command("deploy", &project, &AddOptions::default()).unwrap_err();

    assert!(error.to_string().contains("already defines"), "{error}");
}

#[test]
fn rejects_project_without_marker() {
    let directory = tempdir().unwrap();
    fs::create_dir(directory.path().join("src")).unwrap();
    fs::write(directory.path().join("src/main.rs"), "fn main() {}\n").unwrap();

    let error = add_command("deploy", directory.path(), &AddOptions::default()).unwrap_err();

    assert!(error.to_string().contains("zora:add-commands"), "{error}");
}

#[test]
fn rejects_nested_commands_without_a_parent() {
    let (_parent, project) = scaffold("demo-app");

    let error = add_command_path(
        &["missing".to_owned(), "child".to_owned()],
        &project,
        &AddOptions::default(),
    )
    .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("parent command 'missing' does not exist"),
        "{error}"
    );
}

#[test]
fn rejects_duplicate_derive_commands() {
    let (_parent, project) = scaffold("demo-app");

    let error = add_command("hello", &project, &AddOptions::default()).unwrap_err();

    assert!(
        error
            .to_string()
            .contains("already defines command 'hello'"),
        "{error}"
    );
}

#[test]
fn allows_same_leaf_under_different_parents() {
    let (_parent, project) = scaffold("demo-app");
    add_command("deploy", &project, &AddOptions::default()).unwrap();
    add_command("build", &project, &AddOptions::default()).unwrap();

    add_command_path(
        &["deploy".to_owned(), "status".to_owned()],
        &project,
        &AddOptions::default(),
    )
    .unwrap();
    add_command_path(
        &["build".to_owned(), "status".to_owned()],
        &project,
        &AddOptions::default(),
    )
    .unwrap();
}

#[test]
fn rejects_duplicate_nested_commands() {
    let (_parent, project) = scaffold("demo-app");
    add_command("deploy", &project, &AddOptions::default()).unwrap();
    add_command_path(
        &["deploy".to_owned(), "status".to_owned()],
        &project,
        &AddOptions::default(),
    )
    .unwrap();

    let error = add_command_path(
        &["deploy".to_owned(), "status".to_owned()],
        &project,
        &AddOptions::default(),
    )
    .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("already defines command 'deploy:status'"),
        "{error}"
    );
}

#[test]
fn rejects_invalid_command_names() {
    let (_parent, project) = scaffold("demo-app");

    for name in ["", "bad name", "../evil", "bad/name"] {
        let error = add_command(name, &project, &AddOptions::default()).unwrap_err();
        assert!(
            error.to_string().contains("invalid command name"),
            "{name}: {error}"
        );
    }
}

#[test]
fn rejects_nested_command_paths() {
    let (_parent, project) = scaffold("demo-app");

    let error = add_command("deploy:status", &project, &AddOptions::default()).unwrap_err();

    assert!(
        error
            .to_string()
            .contains("nested command paths are not supported"),
        "{error}"
    );
}
