//! In-place decompressor: extracts a compressed file and frees (hole-punches) the
//! archive's already-read bytes as it goes, so extracting needs room for the output only.
//!
//! Nothing is implemented yet; see `docs/BRIEF.md` for the plan.

/// This crate's version, as in its `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
