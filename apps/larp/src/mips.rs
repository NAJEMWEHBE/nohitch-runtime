//! Clean-room mip-streaming hook installer stub.
//!
//! No title-specific function signatures, offsets, decompiled routines, or
//! game-internal symbol names are included in this public export.

/// Installs build-specific mip-streaming hooks for the image identified by
/// `blake3_hex` loaded at `base`.
///
/// This clean-room export ships no title-specific hook tables, so this is a
/// no-op that installs zero hooks.
pub fn install(_blake3_hex: &str, _base: usize) -> Result<(), String> {
    Ok(())
}
