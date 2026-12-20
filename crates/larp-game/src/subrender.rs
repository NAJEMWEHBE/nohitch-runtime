//! Generic parallel recording-thread hook descriptor types.
//!
//! This clean-room public export ships only generic structs and an empty table.
//! No title-specific table layouts, TLS offsets, or instruction sites are
//! included.

use crate::hooks::HookSpec;

/// Describes a build-specific recording-thread expansion configuration.
#[derive(Debug, Clone, Copy)]
pub struct SubrenderSpec {
    /// BLAKE3 hex digest of the executable image.
    pub blake3: &'static str,
    pub max_workers: usize,
    pub entries: &'static [HookSpec],
}

/// Empty subrender table shipped in this clean-room public export.
pub const SUBRENDER_BUILDS: &[SubrenderSpec] = &[];

/// Returns the subrender table for `blake3_hex`, or `None`.
pub fn subrender(blake3_hex: &str) -> Option<&'static SubrenderSpec> {
    SUBRENDER_BUILDS
        .iter()
        .find(|s| s.blake3.eq_ignore_ascii_case(blake3_hex))
}
