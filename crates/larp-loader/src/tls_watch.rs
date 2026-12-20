//! Clean-room no-op stub for optional TLS write diagnostics.
//!
//! No title-specific offsets, thread-local layouts, or hardware debug-register
//! watches are included in this public build.

/// Counters reported by the optional TLS watch diagnostic.
#[derive(Clone, Copy, Debug, Default)]
pub struct TlsWatchCounts {
    /// Threads with an active watch.
    pub threads_armed: u32,
    /// Threads where watch setup failed.
    pub threads_not_set: u32,
    /// Threads where watch verification failed.
    pub threads_not_firing: u32,
    /// Total recorded writes.
    pub hits: u64,
    /// Recorded writes holding small non-zero values.
    pub small_hits: u64,
}

/// Returns empty counts in this clean-room build.
pub fn tls_watch_counts() -> TlsWatchCounts {
    TlsWatchCounts::default()
}

/// No-op installer in this clean-room build.
pub(crate) fn install() {}

/// No-op per-thread hook in this clean-room build.
pub(crate) fn arm_this_thread() {}
