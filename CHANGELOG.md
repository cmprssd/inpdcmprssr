# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-11-28

### Added

- `inpdcmprssr extract <ARCHIVE.zst> [-o <OUTPUT>]`: extracts a `.zst` file (one or more
  zstd frames, checksums verified) while freeing the archive's already-read bytes, so it
  needs disk space for the output only. The archive is deleted when done.
- Library: `extract_zst` with a progress callback, and `allocated_size` (a file's real disk
  use).
- Works on Windows NTFS (sparse files, `FSCTL_SET_ZERO_DATA`) and Linux filesystems with
  hole punching (`fallocate`).

### Known limitations

- No resume yet: an interrupted extraction loses the archive's freed part.
- No `.tar.zst` unpacking yet (the output is the decompressed stream), no gzip or ZIP.
- Filesystems that can't punch holes (FAT32, exFAT) and different drives aren't detected
  up front yet.
