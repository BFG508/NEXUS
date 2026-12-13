use std::process::Command;

#[test]
fn version_command_matches_package_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_aegis"))
        .arg("version")
        .output()
        .unwrap();
    assert!(output.status.success());
    let expected = include_str!("../VERSION").trim();
    assert_eq!(String::from_utf8(output.stdout).unwrap().trim(), expected);
}
