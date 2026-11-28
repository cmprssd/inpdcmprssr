# Decisions

Dated entries: question, choice, reason. Newest at the bottom.

## 2026-11-11 (from the backlog brief)

- **Build on HatchZip or our own engine?** → Our own. User's choice, made knowing HatchZip exists (it lacks `.tar.zst`; its design is a reference).
- **Owner and name?** → `cmprssd/inpdcmprssr`. Abbreviated like the other cmprssd repos (the cmprssd naming exception).
- **Form?** → A Rust library crate plus a small CLI, in its own repo. The cmprssd engines depend on the crate.
- **Where does cmprssd use it?** → Installing a game from a compressed package or disc copy, not converting the game's own install.
- **First formats?** → zstd (`.tar.zst`, `.zst`), gzip (`.tar.gz`, `.gz`) and ZIP. Covers the engines' packages and common archives.
- **First platform?** → Windows NTFS (sparse files, `FSCTL_SET_ZERO_DATA`), then Linux. The games run on Windows.
- **Crash safety in v1?** → Yes: journal, flush output before every free, resume, kill tests. An interrupted run otherwise destroys data.
- **Archive and output on different drives?** → Extract normally without freeing, and say so. Nothing to gain by freeing.
- **Which cmprssd org rules apply?** → Only the shared tooling (Rust, `local-ci`). No progress page, no disc build: this is a library, not a game engine.
- **Licence?** → MIT or Apache-2.0 (dual, the Rust convention).
- **Not doing?** → No GUI, no compression, no RAR or 7z, no encrypted archives.
- **Policy check?** → Allowed: a local file utility; uses no Anthropic services at runtime.

## 2026-11-26 (start)

- **Repo visibility?** → Public, like nfsh and swjkja. User's choice.
- **Key consumer?** → nfsh (`cmprssd/nfsh`), named by the user as where this is most useful: its packages are large. Its install flow is the first real integration target.
- **Policy recheck?** → Still allowed (Usage Policy effective 2026-11-12).

## 2026-11-28 (workspace and local CI)

- **Layout?** → A cargo workspace: `crates/inpdcmprssr` (library) and `crates/inpdcmprssr-cli` (binary `inpdcmprssr`). The engines depend on the library without pulling in CLI code. Decided by Claude, pending review.
- **How do Windows tests run from this Linux machine?** → `.local-ci` copies the tree plus vendored dependencies into `win-sandbox` and runs `cargo test` there (its Rust toolchain, its NTFS `C:`), in parallel with the Linux checks. Cross-compiling would need a MinGW linker installed here; building in the VM needs nothing extra. `win-sandbox` exit 3 (no VM image) fails the run and says "Windows checks NOT RUN", never passes. Decided by Claude, pending review.

## 2026-11-28 (first extraction: `.zst` with hole punching)

- **zstd decoder?** → `ruzstd` (pure Rust, MIT). The C `zstd` crate needs a C compiler, which the Windows VM (GNU toolchain, no Visual Studio) lacks. Trade-off: the decoder holds back one window of output, so freeing lags reading by up to the frame's window size. Decided by Claude, pending review.
- **Linux too, already?** → Yes, the `fallocate` punch (a few lines) alongside NTFS, so the tests also run on this Linux machine. Linux stays "Later" for verification against the success criteria. Decided by Claude, pending review.
- **The archive after a successful extraction?** → Deleted: it's fully freed (all zeros) by then, so keeping it only leaves a misleading file. Decided by Claude, pending review.
- **Free granularity?** → Every 16 MiB read by default (`Options::punch_every`), aligned to 64 KiB (NTFS frees sparse files in 16-cluster units); the output is synced before each free. Decided by Claude, pending review.
- **Windows API bindings?** → Three kernel32 calls declared by hand in `punch.rs`, no `windows-sys`: its raw-dylib linking needs `dlltool` on the GNU toolchain, which the CI VM lacks. Decided by Claude, pending review.
