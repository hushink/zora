use std::fs;

use tempfile::tempdir;
use zora::{Command, Shell};

#[test]
fn bash_completion_script_produces_candidates() {
    if std::process::Command::new("bash")
        .arg("--version")
        .output()
        .is_err()
    {
        return;
    }

    let command = Command::new("fakeapp").action(|_| Ok(()));
    let mut script = Vec::new();
    command
        .render_completion_script_to(Shell::Bash, false, &mut script)
        .unwrap();

    let directory = tempdir().unwrap();
    fs::write(directory.path().join("completion.sh"), script).unwrap();

    let harness = r#"
command() { printf '%s\n' $'--foo\tFoo flag'; }
source completion.sh
COMP_WORDS=(fakeapp --fo)
COMP_CWORD=1
_zora_fakeapp_complete
printf 'RESULT:%s\n' "${COMPREPLY[@]}"
"#;

    let output = std::process::Command::new("bash")
        .current_dir(directory.path())
        .args(["-c", harness])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("RESULT:--foo"), "{stdout}");
}
