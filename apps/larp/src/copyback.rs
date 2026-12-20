//! Clean-room GPU copy-back hook stub.
//!
//! No title-specific function rewrites, struct offsets, or hooks are included
//! in this public export.

/// Installs build-specific copy-back hooks for `blake3_hex` at `base`.
///
/// This clean-room export ships no title-specific hook tables, so this is a
/// no-op.
pub fn install(_blake3_hex: &str, _base: usize) -> Result<(), String> {
    Ok(())
}
