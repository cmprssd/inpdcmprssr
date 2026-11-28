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
    assert_eq!(String::from_utf8_lossy(&out.stdout), "inpdcmprssr 0.1.0\n");
}

#[test]
fn unknown_argument_exits_2_with_usage() {
    let out = run(&["--bogus"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).starts_with("Usage: inpdcmprssr"));
}

#[test]
fn extract_writes_output_and_deletes_archive() {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cli-extract");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let data: Vec<u8> = (0..300_000u32).map(|i| (i * 7 % 251) as u8).collect();
    let archive = dir.join("data.bin.zst");
    let packed =
        ruzstd::encoding::compress_to_vec(&data[..], ruzstd::encoding::CompressionLevel::Fastest);
    std::fs::write(&archive, &packed).unwrap();

    let out = run(&["extract", archive.to_str().unwrap()]);

    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(std::fs::read(dir.join("data.bin")).unwrap(), data);
    assert!(!archive.exists());
    let said = String::from_utf8_lossy(&out.stdout);
    assert!(said.starts_with("extracted 300000 bytes to "), "{said}");
    assert!(
        said.ends_with(&format!("({} bytes)\n", packed.len())),
        "{said}"
    );
}

#[test]
fn extract_without_zst_extension_needs_output() {
    let out = run(&["extract", "archive.bin"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("name the output with -o"));
}
