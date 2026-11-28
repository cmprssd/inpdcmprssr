# inpdcmprssr

In-place decompressor. Extracts a compressed file and deletes the parts of it it has already
read as it goes, so extracting doesn't need disk space for both the archive and its output.
A Rust library crate plus a small CLI. Formats: zstd, gzip, ZIP. Windows NTFS first.

Status: 0.1.0 extracts `.zst` files on Windows NTFS and Linux. No resume yet, so an
interrupted run loses the archive's freed part. Plan: [docs/BRIEF.md](docs/BRIEF.md);
changes: [CHANGELOG.md](CHANGELOG.md).

```
inpdcmprssr extract game.pkg.zst            # writes game.pkg, deletes game.pkg.zst
inpdcmprssr extract game.pkg.zst -o out.pkg
```

Checks: `local-ci` runs `.local-ci` (format, clippy, tests on Linux and in a Windows VM).

Licensed under MIT or Apache-2.0, at your option.
