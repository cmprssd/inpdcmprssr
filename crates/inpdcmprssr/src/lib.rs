//! In-place decompressor: extracts a compressed file and frees (hole-punches) the
//! archive's already-read bytes as it goes, so extracting needs room for the output only.
//!
//! So far: `.zst` files on Windows NTFS (and Linux filesystems with hole punching). No
//! journal yet, so an interrupted run loses the archive's freed part; see `docs/BRIEF.md`.

mod punch;
mod zst;

use std::io;
use std::path::Path;

pub use punch::allocated_size;

/// This crate's version, as in its `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How an extraction runs.
#[derive(Debug, Clone)]
pub struct Options {
    /// Free the archive's read bytes each time at least this many have built up. Smaller
    /// keeps peak disk use lower; each step also flushes the output to disk. Default 16 MiB.
    pub punch_every: u64,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            punch_every: 16 << 20,
        }
    }
}

/// Where an extraction is, in bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Progress {
    /// The archive's length (it keeps this length; freed bytes read as zeros).
    pub archive_len: u64,
    /// Archive bytes read so far.
    pub archive_read: u64,
    /// Archive bytes freed so far, all from the start of the file.
    pub archive_freed: u64,
    /// Bytes written to the output so far.
    pub output_written: u64,
}

/// Extracts the `.zst` file `archive` to the new file `output` (which must not exist),
/// freeing the archive's bytes as they are read. `on_progress` is called after each free.
///
/// On success the archive is fully freed and then deleted. On an error it is left partly
/// freed: nothing resumes it yet.
pub fn extract_zst(
    archive: &Path,
    output: &Path,
    options: &Options,
    mut on_progress: impl FnMut(&Progress),
) -> io::Result<Progress> {
    let progress = zst::extract(archive, output, options, &mut on_progress)?;
    std::fs::remove_file(archive)?;
    Ok(progress)
}
