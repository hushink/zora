use std::fs;

use tempfile::tempdir;
use zora_cli::{AddOptions, NewOptions, add_command, create_project};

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
