use std::fs;
use std::process::{Command, Output};

use tempfile::tempdir;

fn zora() -> Command {
    Command::new(env!("CARGO_BIN_EXE_zora"))
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn prints_help_without_arguments() {
    let output = zora().output().unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = stdout(&output);
    assert!(
        stdout.contains("Scaffold zora command-line applications"),
        "{stdout}"
    );
    assert!(stdout.contains("Usage:"), "{stdout}");
    assert!(stdout.contains("new"), "{stdout}");
}

#[test]
fn prints_version() {
    let output = zora().arg("--version").output().unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = stdout(&output);
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")), "{stdout}");
}

#[test]
fn help_subcommand_describes_new() {
    let output = zora().args(["help", "new"]).output().unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = stdout(&output);
    assert!(stdout.contains("Create a new zora project"), "{stdout}");
    assert!(stdout.contains("--builder"), "{stdout}");
    assert!(stdout.contains("--git"), "{stdout}");
}

#[test]
fn scaffolds_project_in_current_directory() {
    let directory = tempdir().unwrap();
    let output = zora()
        .current_dir(directory.path())
        .args(["new", "demo-app"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(directory.path().join("demo-app/src/main.rs").exists());
    assert!(stdout(&output).contains("Created project at"));
}

#[test]
fn scaffolds_builder_project() {
    let directory = tempdir().unwrap();
    let output = zora()
        .current_dir(directory.path())
        .args(["new", "builder-app", "--builder"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let main = fs::read_to_string(directory.path().join("builder-app/src/main.rs")).unwrap();
    assert!(main.contains("Command::new"), "{main}");
    assert!(!main.contains("ZoraParser"), "{main}");
}

#[test]
fn missing_project_name_is_a_usage_error() {
    let output = zora().arg("new").output().unwrap();

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    let stderr = stderr(&output);
    assert!(stderr.contains("required argument '<name>'"), "{stderr}");
    assert!(stderr.contains("Usage:"), "{stderr}");
}

#[test]
fn existing_project_directory_is_a_runtime_error() {
    let directory = tempdir().unwrap();
    fs::create_dir(directory.path().join("demo")).unwrap();

    let output = zora()
        .current_dir(directory.path())
        .args(["new", "demo"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("already exists"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn invalid_project_name_is_a_runtime_error() {
    let directory = tempdir().unwrap();
    let output = zora()
        .current_dir(directory.path())
        .args(["new", "../evil"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("invalid project name"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn scaffolds_project_under_path() {
    let current = tempdir().unwrap();
    let parent = tempdir().unwrap();
    let target = parent.path().join("nested");

    let output = zora()
        .current_dir(current.path())
        .args(["new", "demo", "--path"])
        .arg(&target)
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(target.join("demo/src/main.rs").exists());
    assert!(!current.path().join("demo").exists());
}

#[test]
fn help_lists_path_flag() {
    let output = zora().args(["help", "new"]).output().unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = stdout(&output);
    assert!(stdout.contains("--path"), "{stdout}");
}

#[test]
fn scaffolds_project_with_metadata_flags() {
    let directory = tempdir().unwrap();
    let output = zora()
        .current_dir(directory.path())
        .args([
            "new",
            "meta-app",
            "--description",
            "Demo tool",
            "--author",
            "Ada Lovelace",
            "--license",
            "MIT",
        ])
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let project = directory.path().join("meta-app");
    let cargo = fs::read_to_string(project.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("description = \"Demo tool\""), "{cargo}");
    assert!(cargo.contains("authors = [\"Ada Lovelace\"]"), "{cargo}");
    assert!(cargo.contains("license = \"MIT\""), "{cargo}");

    let main = fs::read_to_string(project.join("src/main.rs")).unwrap();
    assert!(main.contains("about = \"Demo tool\""), "{main}");
}

#[test]
fn dry_run_lists_files_without_creating_the_project() {
    let directory = tempdir().unwrap();
    let output = zora()
        .current_dir(directory.path())
        .args(["new", "planned-app", "--dry-run"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = stdout(&output);
    assert!(stdout.contains("Would create project at"), "{stdout}");
    assert!(stdout.contains("Cargo.toml"), "{stdout}");
    assert!(stdout.contains("src/main.rs"), "{stdout}");
    assert!(!directory.path().join("planned-app").exists());
}

#[test]
fn adds_command_to_generated_project() {
    let directory = tempdir().unwrap();
    let created = zora()
        .current_dir(directory.path())
        .args(["new", "demo-app"])
        .output()
        .unwrap();
    assert!(created.status.success(), "{}", stderr(&created));

    let output = zora()
        .current_dir(directory.path().join("demo-app"))
        .args(["add", "deploy", "--about", "Deploy application"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let main = fs::read_to_string(directory.path().join("demo-app/src/main.rs")).unwrap();
    assert!(main.contains("zora::Command::new(\"deploy\")"), "{main}");
    assert!(main.contains(".about(\"Deploy application\")"), "{main}");
}

#[test]
fn adds_nested_command_to_generated_project() {
    let directory = tempdir().unwrap();
    let created = zora()
        .current_dir(directory.path())
        .args(["new", "demo-app"])
        .output()
        .unwrap();
    assert!(created.status.success(), "{}", stderr(&created));

    let parent = zora()
        .current_dir(directory.path().join("demo-app"))
        .args(["add", "deploy"])
        .output()
        .unwrap();
    assert!(parent.status.success(), "{}", stderr(&parent));

    let output = zora()
        .current_dir(directory.path().join("demo-app"))
        .args(["add", "deploy:status", "--about", "Show deployment status"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let main = fs::read_to_string(directory.path().join("demo-app/src/main.rs")).unwrap();
    assert!(
        main.contains(".configure_subcommand(\"deploy\", |command| {"),
        "{main}"
    );
    assert!(main.contains("zora::Command::new(\"status\")"), "{main}");

    let parent = main.find("zora::Command::new(\"deploy\")").unwrap();
    let configure = main.find(".configure_subcommand(\"deploy\"").unwrap();
    assert!(parent < configure, "{main}");
}

#[test]
fn adds_deeply_nested_command_to_generated_project() {
    let directory = tempdir().unwrap();
    let created = zora()
        .current_dir(directory.path())
        .args(["new", "demo-app"])
        .output()
        .unwrap();
    assert!(created.status.success(), "{}", stderr(&created));

    for name in ["one", "one:two", "one:two:three"] {
        let output = zora()
            .current_dir(directory.path().join("demo-app"))
            .args(["add", name])
            .output()
            .unwrap();
        assert!(output.status.success(), "{name}: {}", stderr(&output));
    }

    let main = fs::read_to_string(directory.path().join("demo-app/src/main.rs")).unwrap();
    assert!(
        main.contains(".configure_subcommand(\"one\", |command| {"),
        "{main}"
    );
    assert!(
        main.contains(".configure_subcommand(\"two\", |command| {"),
        "{main}"
    );
    assert!(main.contains("zora::Command::new(\"three\")"), "{main}");
}

#[test]
fn add_reports_missing_parent_command() {
    let directory = tempdir().unwrap();
    let created = zora()
        .current_dir(directory.path())
        .args(["new", "demo-app"])
        .output()
        .unwrap();
    assert!(created.status.success(), "{}", stderr(&created));

    let output = zora()
        .current_dir(directory.path().join("demo-app"))
        .args(["add", "missing:child"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("parent command 'missing' does not exist"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn add_reports_missing_project() {
    let directory = tempdir().unwrap();
    let output = zora()
        .current_dir(directory.path())
        .args(["add", "deploy"])
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("src/main.rs not found"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn help_lists_add_command() {
    let output = zora().output().unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("add"), "{}", stdout(&output));
}

#[test]
fn scaffolds_mit_license_file_from_metadata_flags() {
    let directory = tempdir().unwrap();
    let output = zora()
        .current_dir(directory.path())
        .args([
            "new",
            "mit-app",
            "--license",
            "MIT",
            "--author",
            "Ada Lovelace",
        ])
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let license = fs::read_to_string(directory.path().join("mit-app/LICENSE")).unwrap();
    assert!(license.contains("MIT License"), "{license}");
    assert!(license.contains("Ada Lovelace"), "{license}");
}

#[test]
fn dry_run_lists_apache_license_file() {
    let directory = tempdir().unwrap();
    let output = zora()
        .current_dir(directory.path())
        .args(["new", "apache-app", "--dry-run", "--license", "Apache-2.0"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("LICENSE"), "{}", stdout(&output));
    assert!(!directory.path().join("apache-app").exists());
}

#[test]
fn scaffolds_github_ci_workflow() {
    let directory = tempdir().unwrap();
    let output = zora()
        .current_dir(directory.path())
        .args(["new", "ci-app", "--ci"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let workflow =
        fs::read_to_string(directory.path().join("ci-app/.github/workflows/ci.yml")).unwrap();
    assert!(workflow.contains("name: CI"), "{workflow}");
    assert!(workflow.contains("cargo test --all-features"), "{workflow}");
}

#[test]
fn dry_run_lists_ci_workflow() {
    let directory = tempdir().unwrap();
    let output = zora()
        .current_dir(directory.path())
        .args(["new", "ci-app", "--dry-run", "--ci"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("ci.yml"), "{}", stdout(&output));
    assert!(!directory.path().join("ci-app").exists());
}

#[test]
fn help_lists_ci_flag() {
    let output = zora().args(["help", "new"]).output().unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("--ci"), "{}", stdout(&output));
}

#[test]
fn help_lists_dry_run_flag() {
    let output = zora().args(["help", "new"]).output().unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("--dry-run"), "{}", stdout(&output));
}

#[test]
fn help_lists_metadata_flags() {
    let output = zora().args(["help", "new"]).output().unwrap();

    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = stdout(&output);
    assert!(stdout.contains("--description"), "{stdout}");
    assert!(stdout.contains("--author"), "{stdout}");
    assert!(stdout.contains("--license"), "{stdout}");
}
