use std::fs;
use std::path::PathBuf;

use tempfile::tempdir;
use zora::{Command, Shell};

fn usable_bash() -> Option<PathBuf> {
    #[cfg(windows)]
    let candidates = vec![
        PathBuf::from("bash"),
        PathBuf::from(r"C:\Program Files\Git\bin\bash.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Git\bin\bash.exe"),
    ];
    #[cfg(not(windows))]
    let candidates = vec![PathBuf::from("bash")];
    candidates.into_iter().find(|candidate| {
        std::process::Command::new(candidate)
            .arg("--version")
            .output()
            .is_ok_and(|output| output.status.success())
    })
}

#[test]
fn bash_completion_script_produces_candidates() {
    let Some(bash) = usable_bash() else {
        return;
    };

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

    let output = std::process::Command::new(&bash)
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
