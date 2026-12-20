//! Clean-room parallel recording-thread hook stub.
//!
//! No title-specific table addresses, TLS offsets, assembly thunks, or hooks
//! are included in this public export.

/// Configures additional recording threads for `blake3_hex` at `base`.
///
/// This clean-room export ships no title-specific patch tables, so this is a
/// no-op.
pub fn recording_threads(_blake3_hex: &str, _base: usize) {}
