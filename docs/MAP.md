# Code map

One line per file format, decoder, system and tool, with its path. Update it in the PR that
adds, moves or renames a module.

## Entry points

- `crates/inpdcmprssr-cli/src/main.rs`: the `inpdcmprssr` CLI (`extract`).
- `crates/inpdcmprssr/src/lib.rs`: the library API (`extract_zst`, `Options`, `Progress`,
  `allocated_size`).

## Formats and systems

- `crates/inpdcmprssr/src/zst.rs`: `.zst` extraction loop (ruzstd decoder, multi-frame,
  checksum), and `next_punch`, which picks the archive range to free next.
- `crates/inpdcmprssr/src/punch.rs`: hole punching and allocated size, per OS (Windows
  `FSCTL_SET_SPARSE`/`FSCTL_SET_ZERO_DATA`/`GetCompressedFileSizeW`, Linux `fallocate`).

## Checks

- `.local-ci`: format, clippy (Linux and Windows targets), Linux tests; Windows tests in
  parallel in a throwaway VM (`win-sandbox`).
- `ci/windows.ps1`: what runs in the VM: `cargo test` on its NTFS `C:` drive, offline with
  vendored dependencies.
- `crates/inpdcmprssr/tests/zst.rs`: extraction tests, incl. allocation dropping as it goes.
- `crates/inpdcmprssr-cli/tests/cli.rs`: CLI tests (run the built binary).

## Docs

- `docs/BRIEF.md`: spec. `docs/DECISIONS.md`: decisions, newest last.
