//! `inpdcmprssr`: extract an archive while freeing its already-read bytes.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
Usage: inpdcmprssr extract <ARCHIVE.zst> [-o <OUTPUT>]
       inpdcmprssr --help | --version

Extracts ARCHIVE.zst to OUTPUT (default: ARCHIVE without .zst), freeing the archive's
bytes as they are read, so it needs disk space for the output only. The archive is
deleted when done.

Warning: no resume yet. If extraction is interrupted, the archive's freed part is lost.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let (archive, output) = match args.as_slice() {
        [] | ["-h" | "--help"] => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        ["-V" | "--version"] => {
            println!("inpdcmprssr {}", inpdcmprssr::VERSION);
            return ExitCode::SUCCESS;
        }
        ["extract", archive] => (Path::new(archive), default_output(Path::new(archive))),
        ["extract", archive, "-o", output] | ["extract", "-o", output, archive] => {
            (Path::new(archive), Some(PathBuf::from(output)))
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let Some(output) = output else {
        eprintln!(
            "inpdcmprssr: {} doesn't end in .zst; name the output with -o",
            archive.display()
        );
        return ExitCode::from(2);
    };
    let options = inpdcmprssr::Options::default();
    match inpdcmprssr::extract_zst(archive, &output, &options, |_| {}) {
        Ok(p) => {
            println!(
                "extracted {} bytes to {}; freed and deleted {} ({} bytes)",
                p.output_written,
                output.display(),
                archive.display(),
                p.archive_len
            );
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("inpdcmprssr: {}: {e}", archive.display());
            ExitCode::FAILURE
        }
    }
}

/// `x.zst` → `x`; `None` without a `.zst` extension.
fn default_output(archive: &Path) -> Option<PathBuf> {
    let is_zst = archive
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("zst"));
    is_zst.then(|| archive.with_extension(""))
}
