# Code map

One line per file format, decoder, system and tool, with its path. Update it in the PR that
adds, moves or renames a module.

## Entry points

- `crates/inpdcmprssr-cli/src/main.rs`: the `inpdcmprssr` CLI (argument handling only so far).
- `crates/inpdcmprssr/src/lib.rs`: the library crate the cmprssd engines depend on.

## Checks

- `.local-ci`: format, clippy (Linux and Windows targets), Linux tests; Windows tests in
  parallel in a throwaway VM (`win-sandbox`).
- `ci/windows.ps1`: what runs in the VM: `cargo test` on its NTFS `C:` drive, offline with
  vendored dependencies.
- `crates/inpdcmprssr-cli/tests/cli.rs`: CLI tests (run the built binary).

## Docs

- `docs/BRIEF.md`: spec. `docs/DECISIONS.md`: decisions, newest last.
