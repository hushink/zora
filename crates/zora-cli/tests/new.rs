use std::fs;
use std::process::Command;

use tempfile::tempdir;
use zora_cli::{NewOptions, create_project};

#[test]
fn scaffolds_derive_project() {
    let parent = tempdir().unwrap();
    let project = create_project("demo-app", parent.path(), &NewOptions::default()).unwrap();

    assert_eq!(project, parent.path().join("demo-app"));
    assert!(project.join("src/main.rs").exists());

    let cargo = fs::read_to_string(project.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("name = \"demo-app\""), "{cargo}");
    assert!(cargo.contains("zora-derive"), "{cargo}");

    let main = fs::read_to_string(project.join("src/main.rs")).unwrap();
    assert!(main.contains("ZoraParser"), "{main}");
    assert!(main.contains("configure_subcommand"), "{main}");
    assert!(main.contains("zora::ExitCode"), "{main}");

    let readme = fs::read_to_string(project.join("README.md")).unwrap();
    assert!(readme.contains("# demo-app"), "{readme}");

    let ignore = fs::read_to_string(project.join(".gitignore")).unwrap();
    assert!(ignore.contains("/target"), "{ignore}");
}

#[test]
fn scaffolds_builder_project() {
    let parent = tempdir().unwrap();
    let options = NewOptions {
        builder: true,
        git: false,
    };
    let project = create_project("builder-app", parent.path(), &options).unwrap();

    let cargo = fs::read_to_string(project.join("Cargo.toml")).unwrap();
    assert!(!cargo.contains("zora-derive"), "{cargo}");

    let main = fs::read_to_string(project.join("src/main.rs")).unwrap();
    assert!(main.contains("Command::new(\"builder-app\")"), "{main}");
    assert!(main.contains("persistent_flag"), "{main}");
    assert!(!main.contains("ZoraParser"), "{main}");
}

#[test]
fn rejects_existing_directory() {
    let parent = tempdir().unwrap();
    fs::create_dir(parent.path().join("demo")).unwrap();

    let error = create_project("demo", parent.path(), &NewOptions::default()).unwrap_err();

    assert!(error.to_string().contains("already exists"), "{error}");
}

#[test]
fn rejects_invalid_project_names() {
    let parent = tempdir().unwrap();

    for name in ["", "../evil", "bad/name", "bad name"] {
        let error = create_project(name, parent.path(), &NewOptions::default()).unwrap_err();
        assert!(
            error.to_string().contains("invalid project name"),
            "{name}: {error}"
        );
    }
}

#[test]
fn initializes_git_repository_when_requested() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }

    let parent = tempdir().unwrap();
    let options = NewOptions {
        builder: false,
        git: true,
    };
    let project = create_project("git-app", parent.path(), &options).unwrap();

    assert!(project.join(".git").exists());
}
