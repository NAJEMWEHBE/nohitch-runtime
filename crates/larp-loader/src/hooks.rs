//! Generic per-build hook registration API.
//!
//! This public export contains no title-specific build hashes or hardcoded
//! offsets. Every lookup checks a build table and returns `None` for unknown
//! builds.

/// A known build entry associating a BLAKE3 hash prefix with a heartbeat offset.
#[derive(Debug, Clone, Copy)]
pub struct HeartbeatEntry {
    /// Lower-case hex prefix of the executable's BLAKE3 hash.
    pub blake3_prefix: &'static str,
    /// Relative virtual address of the heartbeat counter within the mapped image.
    pub rva: usize,
}

/// Registered build-specific heartbeat hooks. Empty in the public clean-room export.
pub const HEARTBEAT_BUILDS: &[HeartbeatEntry] = &[];

/// Looks up the address of a title's watchdog heartbeat in the image at `base`
/// whose original BLAKE3 is `hash`; returns `None` for unknown builds.
pub fn watchdog_heartbeat(base: usize, hash: &blake3::Hash) -> Option<usize> {
    let hex = hash.to_hex();
    HEARTBEAT_BUILDS
        .iter()
        .find(|entry| hex.starts_with(entry.blake3_prefix))
        .map(|entry| base + entry.rva)
}
