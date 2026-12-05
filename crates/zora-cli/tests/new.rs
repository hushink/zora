use std::fs;
use std::path::Path;
use std::process::Command;

use tempfile::tempdir;
use zora_cli::{
    NewOptions, ProjectMetadata, ProjectTemplates, create_project, create_project_with_metadata,
    create_project_with_templates, plan_project, plan_project_with_templates,
};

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
fn scaffolds_with_package_metadata() {
    let parent = tempdir().unwrap();
    let metadata = ProjectMetadata {
        description: Some("Demo tool".to_owned()),
        author: Some("Ada Lovelace".to_owned()),
        license: Some("MIT".to_owned()),
    };

    let project =
        create_project_with_metadata("meta-app", parent.path(), &NewOptions::default(), &metadata)
            .unwrap();

    let cargo = fs::read_to_string(project.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("description = \"Demo tool\""), "{cargo}");
    assert!(cargo.contains("authors = [\"Ada Lovelace\"]"), "{cargo}");
    assert!(cargo.contains("license = \"MIT\""), "{cargo}");

    let main = fs::read_to_string(project.join("src/main.rs")).unwrap();
    assert!(main.contains("about = \"Demo tool\""), "{main}");
}

#[test]
fn escapes_package_metadata() {
    let parent = tempdir().unwrap();
    let metadata = ProjectMetadata {
        description: Some("say \"hi\" \\ bye".to_owned()),
        author: None,
        license: None,
    };

    let project = create_project_with_metadata(
        "escape-app",
        parent.path(),
        &NewOptions::default(),
        &metadata,
    )
    .unwrap();

    let cargo = fs::read_to_string(project.join("Cargo.toml")).unwrap();
    assert!(
        cargo.contains("description = \"say \\\"hi\\\" \\\\ bye\""),
        "{cargo}"
    );
}

#[test]
fn scaffolds_against_current_zora_release_line() {
    let parent = tempdir().unwrap();
    let project = create_project("version-app", parent.path(), &NewOptions::default()).unwrap();
    let cargo = fs::read_to_string(project.join("Cargo.toml")).unwrap();
    let release_line = env!("CARGO_PKG_VERSION")
        .rsplit_once('.')
        .map(|(line, _)| line)
        .unwrap();

    assert!(
        cargo.contains(&format!("zora = \"{release_line}\"")),
        "{cargo}"
    );
    assert!(
        cargo.contains(&format!("zora-derive = \"{release_line}\"")),
        "{cargo}"
    );
}

#[test]
fn plans_project_without_writing() {
    let parent = tempdir().unwrap();
    let plan = plan_project(
        "planned-app",
        parent.path(),
        &NewOptions::default(),
        &ProjectMetadata::default(),
    )
    .unwrap();

    assert_eq!(plan.directory(), parent.path().join("planned-app"));
    assert!(!plan.directory().exists());
    assert_eq!(
        plan.files()
            .iter()
            .map(|file| file.path())
            .collect::<Vec<_>>(),
        [
            Path::new("Cargo.toml"),
            Path::new("src/main.rs"),
            Path::new("README.md"),
            Path::new(".gitignore"),
        ]
    );
    let cargo = plan
        .files()
        .iter()
        .find(|file| file.path() == Path::new("Cargo.toml"))
        .expect("Cargo.toml");
    assert!(cargo.contents().contains("name = \"planned-app\""));
}

#[test]
fn plan_rejects_existing_directory() {
    let parent = tempdir().unwrap();
    fs::create_dir(parent.path().join("demo")).unwrap();

    let error = plan_project(
        "demo",
        parent.path(),
        &NewOptions::default(),
        &ProjectMetadata::default(),
    )
    .unwrap_err();

    assert!(error.to_string().contains("already exists"), "{error}");
}

#[test]
fn plan_rejects_invalid_project_names() {
    let parent = tempdir().unwrap();

    let error = plan_project(
        "../evil",
        parent.path(),
        &NewOptions::default(),
        &ProjectMetadata::default(),
    )
    .unwrap_err();

    assert!(
        error.to_string().contains("invalid project name"),
        "{error}"
    );
}

#[test]
fn scaffolds_mit_license_file() {
    let parent = tempdir().unwrap();
    let metadata = ProjectMetadata {
        description: None,
        author: Some("Ada Lovelace".to_owned()),
        license: Some("MIT".to_owned()),
    };

    let project =
        create_project_with_metadata("mit-app", parent.path(), &NewOptions::default(), &metadata)
            .unwrap();

    let license = fs::read_to_string(project.join("LICENSE")).unwrap();
    assert!(license.contains("MIT License"), "{license}");
    assert!(license.contains("Copyright (c)"), "{license}");
    assert!(license.contains("Ada Lovelace"), "{license}");
    assert!(
        license.contains("Permission is hereby granted"),
        "{license}"
    );
}

#[test]
fn scaffolds_apache_license_file() {
    let parent = tempdir().unwrap();
    let metadata = ProjectMetadata {
        description: None,
        author: None,
        license: Some("Apache-2.0".to_owned()),
    };

    let project = create_project_with_metadata(
        "apache-app",
        parent.path(),
        &NewOptions::default(),
        &metadata,
    )
    .unwrap();

    let license = fs::read_to_string(project.join("LICENSE")).unwrap();
    assert!(license.contains("Apache License"), "{license}");
    assert!(license.contains("Version 2.0, January 2004"), "{license}");
}

#[test]
fn scaffolds_additional_spdx_license_files() {
    let parent = tempdir().unwrap();
    let cases = [
        ("BSD-2-Clause", "BSD 2-Clause License"),
        ("BSD-3-Clause", "BSD 3-Clause License"),
        ("ISC", "ISC License"),
        ("Unlicense", "public domain"),
        ("Zlib", "zlib License"),
    ];

    for (spdx, marker) in cases {
        let metadata = ProjectMetadata {
            description: None,
            author: Some("Ada Lovelace".to_owned()),
            license: Some(spdx.to_owned()),
        };
        let project = create_project_with_metadata(
            &format!("license-{}", spdx.to_ascii_lowercase()),
            parent.path(),
            &NewOptions::default(),
            &metadata,
        )
        .unwrap();
        let license = fs::read_to_string(project.join("LICENSE")).unwrap();
        assert!(license.contains(marker), "{spdx}: {license}");
    }
}

#[test]
fn does_not_generate_license_files_for_other_spdx_names() {
    let parent = tempdir().unwrap();
    let metadata = ProjectMetadata {
        description: None,
        author: None,
        license: Some("MPL-2.0".to_owned()),
    };

    let project =
        create_project_with_metadata("mpl-app", parent.path(), &NewOptions::default(), &metadata)
            .unwrap();

    assert!(!project.join("LICENSE").exists());
}

#[test]
fn plans_license_file_without_writing() {
    let parent = tempdir().unwrap();
    let metadata = ProjectMetadata {
        description: None,
        author: None,
        license: Some("MIT".to_owned()),
    };

    let plan = plan_project("mit-app", parent.path(), &NewOptions::default(), &metadata).unwrap();

    assert!(!plan.directory().exists());
    assert!(
        plan.files()
            .iter()
            .any(|file| file.path() == Path::new("LICENSE"))
    );
}

#[test]
fn scaffolds_github_ci_workflow() {
    let parent = tempdir().unwrap();
    let templates = ProjectTemplates { ci: true };

    let project = create_project_with_templates(
        "ci-app",
        parent.path(),
        &NewOptions::default(),
        &ProjectMetadata::default(),
        &templates,
    )
    .unwrap();

    let workflow = fs::read_to_string(project.join(".github/workflows/ci.yml")).unwrap();
    assert!(workflow.contains("name: CI"), "{workflow}");
    assert!(workflow.contains("actions/checkout"), "{workflow}");
    assert!(workflow.contains("cargo test --all-features"), "{workflow}");
}

#[test]
fn scaffolds_github_ci_with_current_action_versions() {
    let parent = tempdir().unwrap();
    let templates = ProjectTemplates { ci: true };

    let project = create_project_with_templates(
        "ci-app",
        parent.path(),
        &NewOptions::default(),
        &ProjectMetadata::default(),
        &templates,
    )
    .unwrap();

    let workflow = fs::read_to_string(project.join(".github/workflows/ci.yml")).unwrap();
    assert!(workflow.contains("actions/checkout@v7"), "{workflow}");
    assert!(
        workflow.contains("dtolnay/rust-toolchain@stable"),
        "{workflow}"
    );
}

#[test]
fn plans_github_ci_workflow_without_writing() {
    let parent = tempdir().unwrap();
    let templates = ProjectTemplates { ci: true };

    let plan = plan_project_with_templates(
        "ci-app",
        parent.path(),
        &NewOptions::default(),
        &ProjectMetadata::default(),
        &templates,
    )
    .unwrap();

    assert!(!plan.directory().exists());
    assert!(
        plan.files()
            .iter()
            .any(|file| file.path() == Path::new(".github/workflows/ci.yml"))
    );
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
