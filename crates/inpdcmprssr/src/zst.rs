//! Extracting a `.zst` file (one or more zstd frames) while punching out the archive bytes
//! the decoder has already read.

use crate::punch;
use crate::{Options, Progress};
use ruzstd::decoding::StreamingDecoder;
use std::cell::Cell;
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;

/// Reads `inner`, adding each byte count read to `read`.
struct Counting<'a, R> {
    inner: R,
    read: &'a Cell<u64>,
}

impl<R: Read> Read for Counting<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.read.set(self.read.get() + n as u64);
        Ok(n)
    }
}

/// The archive range to punch next, as `(offset, len)`, once at least `every` bytes past
/// `freed` have been read: everything read so far, rounded down to [`punch::ALIGN`]. `None`
/// while less than that is waiting.
pub(crate) fn next_punch(freed: u64, read: u64, every: u64) -> Option<(u64, u64)> {
    let end = read / punch::ALIGN * punch::ALIGN;
    let len = end.saturating_sub(freed);
    (len > 0 && len >= every).then_some((freed, len))
}

fn invalid(what: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("bad zstd data: {what}"))
}

pub(crate) fn extract(
    archive: &Path,
    output: &Path,
    options: &Options,
    on_progress: &mut dyn FnMut(&Progress),
) -> io::Result<Progress> {
    let src = OpenOptions::new().read(true).write(true).open(archive)?;
    let archive_len = src.metadata()?.len();
    punch::prepare(&src)?;
    let mut out = File::create_new(output)?;

    let read = Cell::new(0);
    let mut input = BufReader::with_capacity(
        1 << 20,
        Counting {
            inner: &src,
            read: &read,
        },
    );
    let mut progress = Progress {
        archive_len,
        ..Progress::default()
    };
    let mut buf = vec![0u8; 128 << 10];

    // Output is flushed to disk before each punch, so freed archive bytes are always already
    // on disk in decoded form.
    let mut free = |progress: &mut Progress, out: &File, offset: u64, len: u64| {
        out.sync_data()?;
        punch::punch(&src, offset, len)?;
        progress.archive_freed = offset + len;
        on_progress(progress);
        io::Result::Ok(())
    };

    if input.fill_buf()?.is_empty() {
        return Err(invalid("the archive is empty"));
    }
    while !input.fill_buf()?.is_empty() {
        let mut frame = StreamingDecoder::new(&mut input).map_err(invalid)?;
        loop {
            let n = frame.read(&mut buf)?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])?;
            progress.output_written += n as u64;
            progress.archive_read = read.get();
            if let Some((offset, len)) = next_punch(
                progress.archive_freed,
                progress.archive_read,
                options.punch_every,
            ) {
                free(&mut progress, &out, offset, len)?;
            }
        }
        let decoder = frame.into_frame_decoder();
        if let (Some(stored), Some(computed)) = (
            decoder.get_checksum_from_data(),
            decoder.get_calculated_checksum(),
        ) {
            if stored != computed {
                return Err(invalid("checksum mismatch"));
            }
        }
    }

    out.sync_all()?;
    progress.archive_read = read.get();
    let freed = progress.archive_freed;
    free(&mut progress, &out, freed, archive_len - freed)?;
    Ok(progress)
}

#[cfg(test)]
mod tests {
    use super::next_punch;

    const K: u64 = 1024;

    #[test]
    fn waits_until_a_full_step_is_read() {
        assert_eq!(next_punch(0, 100 * K, 128 * K), None);
        assert_eq!(next_punch(0, 130 * K, 128 * K), Some((0, 128 * K)));
    }

    #[test]
    fn rounds_down_to_the_alignment() {
        assert_eq!(next_punch(0, 200 * K, 64 * K), Some((0, 192 * K)));
        assert_eq!(next_punch(192 * K, 250 * K, 64 * K), None);
        assert_eq!(
            next_punch(192 * K, 256 * K, 64 * K),
            Some((192 * K, 64 * K))
        );
    }

    #[test]
    fn never_punches_nothing() {
        assert_eq!(next_punch(0, 10, 0), None);
    }
}
