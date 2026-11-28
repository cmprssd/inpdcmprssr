use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_inpdcmprssr"))
        .args(args)
        .output()
        .expect("run inpdcmprssr")
}

#[test]
fn version_prints_crate_version() {
    let out = run(&["--version"]);
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "inpdcmprssr 0.0.0\n");
}

#[test]
fn unknown_argument_exits_2_with_usage() {
    let out = run(&["--bogus"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("Usage: inpdcmprssr"));
}
