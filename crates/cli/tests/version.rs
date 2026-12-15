use std::process::Command;

#[test]
fn version_flag_prints_name_and_version() {
    let out = Command::new(env!("CARGO_BIN_EXE_oblivaroo"))
        .arg("--version")
        .output()
        .expect("run binary");
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "oblivaroo 0.1.0"
    );
}
