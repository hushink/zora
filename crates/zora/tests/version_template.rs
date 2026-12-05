mod common;

use common::SharedBuffer;
use zora::Command;

#[test]
fn renders_custom_version_template() {
    let command = Command::new("app")
        .version("1.2.3")
        .version_template("{name} version {version}");

    let mut output = Vec::new();
    command.render_version_to(&mut output).unwrap();

    assert_eq!(String::from_utf8(output).unwrap(), "app version 1.2.3\n");
}

#[test]
fn version_template_uses_bin_name() {
    let command = Command::new("app")
        .bin_name("my-app")
        .version("1.2.3")
        .version_template("{name} v{version}");

    let mut output = Vec::new();
    command.render_version_to(&mut output).unwrap();

    assert_eq!(String::from_utf8(output).unwrap(), "my-app v1.2.3\n");
}

#[test]
fn subcommand_inherits_root_version_template() {
    let command = Command::new("app")
        .version("1.0")
        .version_template("{name} v{version}")
        .subcommand(Command::new("serve").version("2.0").action(|_| Ok(())));

    let mut output = Vec::new();
    command
        .render_version_for_path(&["app".to_owned(), "serve".to_owned()], &mut output)
        .unwrap();

    assert_eq!(String::from_utf8(output).unwrap(), "app serve v2.0\n");
}

#[test]
fn subcommand_uses_its_version_template() {
    let command = Command::new("app").version("1.0").subcommand(
        Command::new("serve")
            .version("2.0")
            .version_template("{name} release {version}")
            .action(|_| Ok(())),
    );

    let mut output = Vec::new();
    command
        .render_version_for_path(&["app".to_owned(), "serve".to_owned()], &mut output)
        .unwrap();

    assert_eq!(
        String::from_utf8(output).unwrap(),
        "app serve release 2.0\n"
    );
}

#[test]
fn run_with_io_uses_the_version_template() {
    let command = Command::new("app")
        .version("1.2.3")
        .version_template("v{version} ({name})")
        .action(|_| Ok(()));

    let out = SharedBuffer::default();
    let err = SharedBuffer::default();
    let code = command.run_with_io(["app", "--version"], out.clone(), err.clone());

    assert_eq!(code, zora::ExitCode::SUCCESS);
    assert_eq!(out.contents(), "v1.2.3 (app)\n");
    assert!(err.is_empty(), "{}", err.contents());
}
