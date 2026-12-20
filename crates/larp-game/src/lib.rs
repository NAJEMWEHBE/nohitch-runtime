//! Generic interface for title-specific container formats, build identities,
//! and hook tables.
//!
//! This public clean-room export includes only the data types and empty lookup
//! tables — no retail executable hashes, offsets, prologues, or shader tables.

pub mod hooks;
pub mod mips;
pub mod settings;
pub mod shader_pack;
pub mod subrender;

/// A specific build of a title executable recognized by a build profile.
#[derive(Debug, Clone, Copy)]
pub struct KnownBuild {
    /// Human-readable label, e.g. "demo build".
    pub label: &'static str,
    /// BLAKE3 of the executable, hex.
    pub blake3: &'static str,
}

/// Builds supported by this export (empty: no title-specific build data included).
pub const KNOWN_BUILDS: &[KnownBuild] = &[];

/// Looks up a build by the BLAKE3 hash of its executable.
pub fn identify(blake3_hex: &str) -> Option<&'static KnownBuild> {
    KNOWN_BUILDS
        .iter()
        .find(|b| b.blake3.eq_ignore_ascii_case(blake3_hex))
}
