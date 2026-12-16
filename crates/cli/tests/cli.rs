use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const PW: &str = "correct horse";

fn run(vault: &Path, pass: &str, args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_oblivaroo"))
        .arg("--vault")
        .arg(vault)
        .arg("--passphrase-stdin")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Some subcommands exit without reading stdin; a broken pipe is fine.
    let _ = writeln!(child.stdin.take().unwrap(), "{pass}");
    child.wait_with_output().unwrap()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn playbooks() -> String {
    format!("{}/../../playbooks", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn init_add_list_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let v = dir.path().join("v.vault");
    assert!(run(&v, PW, &["vault-init"]).status.success());
    assert!(run(&v, PW, &["tenant", "add", "Family"]).status.success());
    let o = run(
        &v,
        PW,
        &[
            "subject",
            "add",
            "--tenant",
            "family",
            "--name",
            "Mario Rossi",
            "--email",
            "m@example.org",
        ],
    );
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
}

#[test]
fn wrong_passphrase_exits_3() {
    let dir = tempfile::tempdir().unwrap();
    let v = dir.path().join("v.vault");
    run(&v, PW, &["vault-init"]);
    assert_eq!(
        run(&v, "nope", &["tenant", "add", "X"]).status.code(),
        Some(3)
    );
}

#[test]
fn validate_reports_bad_playbook_exit_2() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("bad.yaml"), "id: x\n").unwrap();
    let o = run(
        &dir.path().join("v"),
        PW,
        &["catalog", "validate", dir.path().to_str().unwrap()],
    );
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("bad.yaml"));
}

#[test]
fn brokers_list_jurisdiction_filter() {
    let dir = tempfile::tempdir().unwrap();
    let v = dir.path().join("v");
    let all = run(&v, PW, &["brokers", "list", "--catalog", &playbooks()]);
    assert!(out(&all).contains("example-broker"));
    let none = run(
        &v,
        PW,
        &[
            "brokers",
            "list",
            "--catalog",
            &playbooks(),
            "--jurisdiction",
            "FR",
        ],
    );
    assert!(out(&none).trim().is_empty());
}

#[test]
fn subject_add_output_has_no_pii() {
    let dir = tempfile::tempdir().unwrap();
    let v = dir.path().join("v.vault");
    run(&v, PW, &["vault-init"]);
    run(&v, PW, &["tenant", "add", "T"]);
    let o = run(
        &v,
        PW,
        &[
            "subject",
            "add",
            "--tenant",
            "T",
            "--name",
            "Mario Rossi",
            "--email",
            "m@example.org",
        ],
    );
    let all = format!("{}{}", out(&o), String::from_utf8_lossy(&o.stderr));
    assert!(
        !all.contains("Mario") && !all.contains("example.org"),
        "{all}"
    );
}

#[test]
fn missing_passphrase_source_is_invalid_input() {
    let dir = tempfile::tempdir().unwrap();
    let o = Command::new(env!("CARGO_BIN_EXE_oblivaroo"))
        .arg("--vault")
        .arg(dir.path().join("v"))
        .arg("vault-init")
        .env_remove("OBLIVAROO_PASSPHRASE")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
}
