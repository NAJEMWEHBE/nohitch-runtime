//! Generic streamed-texture hook descriptor types.
//!
//! This clean-room public export ships only generic structs and an empty table.
//! No title-specific function names, offsets, globals, or vtable pointers are
//! included.

use crate::hooks::HookSpec;

/// Describes a build-specific streamed-texture hook configuration.
#[derive(Debug, Clone, Copy)]
pub struct MipSpec {
    /// BLAKE3 hex digest of the executable image.
    pub blake3: &'static str,
    pub entries: &'static [HookSpec],
}

/// Empty streamed-texture table shipped in this clean-room public export.
pub const MIPS: &[MipSpec] = &[];

/// Returns the streamed-texture table for `blake3_hex`, or `None`.
pub fn mips(blake3_hex: &str) -> Option<&'static MipSpec> {
    MIPS.iter()
        .find(|m| m.blake3.eq_ignore_ascii_case(blake3_hex))
}
