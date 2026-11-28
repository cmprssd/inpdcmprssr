//! Extracting a `.zst` frees the archive as it goes. On Windows CI this runs on the VM's
//! NTFS drive; on Linux, on whatever filesystem holds the target directory.

use inpdcmprssr::{Options, allocated_size, extract_zst};
use ruzstd::encoding::{CompressionLevel, compress_to_vec};
use std::fs;
use std::path::PathBuf;

/// A fresh, empty directory for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("zst-{name}"));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// `len` bytes that don't compress (xorshift), so the archive is about as big as its content.
fn noise(len: usize) -> Vec<u8> {
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    (0..len)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x as u8
        })
        .collect()
}

#[test]
fn archive_allocation_drops_while_extracting() {
    let dir = scratch("drops");
    let data = noise(8 << 20);
    let archive = dir.join("data.zst");
    let output = dir.join("data");
    fs::write(
        &archive,
        compress_to_vec(&data[..], CompressionLevel::Fastest),
    )
    .unwrap();
    let before = allocated_size(&archive).unwrap();
    let len = fs::metadata(&archive).unwrap().len();
    assert!(before >= len, "fully allocated before: {before} < {len}");

    let mut samples = Vec::new();
    let options = Options {
        punch_every: 256 << 10,
    };
    let done = extract_zst(&archive, &output, &options, |p| {
        samples.push((p.archive_freed, allocated_size(&archive).unwrap()));
    })
    .unwrap();

    assert_eq!(fs::read(&output).unwrap(), data);
    assert_eq!(done.output_written, data.len() as u64);
    assert_eq!(done.archive_freed, len);
    assert!(!archive.exists(), "archive deleted after extraction");

    // Every free leaves the archive using no more than its unfreed bytes (plus one 64 KiB
    // unit of slack), so its allocation falls step by step to about nothing.
    // Steps come at least every window's worth of input (the decoder holds back one window
    // of output, 1 MiB here), so 8 MiB frees in about 8.
    assert!(samples.len() >= 6, "freed in steps: {samples:?}");
    for (freed, allocated) in &samples {
        assert!(*allocated <= len - freed + (64 << 10), "{samples:?}");
    }
    assert!(
        samples.windows(2).all(|w| w[1].1 <= w[0].1),
        "never grows: {samples:?}"
    );
    assert!(samples.last().unwrap().1 <= 64 << 10, "{samples:?}");
}

#[test]
fn multi_frame_archive_extracts_whole() {
    let dir = scratch("frames");
    let (a, b) = (noise(300 << 10), vec![7u8; 500 << 10]);
    let archive = dir.join("two.zst");
    let output = dir.join("two");
    let mut bytes = compress_to_vec(&a[..], CompressionLevel::Fastest);
    bytes.extend(compress_to_vec(&b[..], CompressionLevel::Fastest));
    fs::write(&archive, bytes).unwrap();

    extract_zst(
        &archive,
        &output,
        &Options {
            punch_every: 64 << 10,
        },
        |_| {},
    )
    .unwrap();

    assert_eq!(fs::read(&output).unwrap(), [a, b].concat());
}

#[test]
fn existing_output_is_refused_and_archive_untouched() {
    let dir = scratch("exists");
    let archive = dir.join("x.zst");
    let output = dir.join("x");
    let bytes = compress_to_vec(&noise(200 << 10)[..], CompressionLevel::Fastest);
    fs::write(&archive, &bytes).unwrap();
    fs::write(&output, b"keep").unwrap();

    let err = extract_zst(&archive, &output, &Options::default(), |_| {}).unwrap_err();

    assert_eq!(err.kind(), std::io::ErrorKind::AlreadyExists);
    assert_eq!(fs::read(&archive).unwrap(), bytes);
    assert_eq!(fs::read(&output).unwrap(), b"keep");
}

#[test]
fn not_zstd_is_refused() {
    let dir = scratch("garbage");
    let archive = dir.join("g.zst");
    fs::write(&archive, b"this is not zstd").unwrap();

    let err = extract_zst(&archive, &dir.join("g"), &Options::default(), |_| {}).unwrap_err();

    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
}
