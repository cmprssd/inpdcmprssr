# inpdcmprssr

In-place decompressor. Extracts a compressed file and deletes the parts of it it has already
read as it goes, so extracting doesn't need disk space for both the archive and its output.
A Rust library crate plus a small CLI. Formats: zstd, gzip, ZIP. Windows NTFS first.

Status: workspace and checks only, nothing extracts yet; see [docs/BRIEF.md](docs/BRIEF.md).

Checks: `local-ci` runs `.local-ci` (format, clippy, tests on Linux and in a Windows VM).

Licensed under MIT or Apache-2.0, at your option.
