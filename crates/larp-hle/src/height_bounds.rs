//! Generic synchronized two-float height-range snapshot helper.
//!
//! Snapshots a `[top, bottom]` float pair as raw `u32` bits so a render pass
//! reads a consistent pair matching the last prepared view.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use larp_game::hooks::HeightBounds;

static TABLE: OnceLock<&'static HeightBounds> = OnceLock::new();
static RANGE: [AtomicU32; 2] = [const { AtomicU32::new(0) }; 2];

/// Registers the descriptor offset for the active build.
pub fn hooked(table: &'static HeightBounds) {
    let _ = TABLE.set(table);
}

/// Snapshots the two-float pair at `phase + range_at`.
///
/// # Safety
/// `phase + range_at` must be readable as two `u32` values.
pub unsafe fn prepared(phase: usize) {
    let Some(table) = TABLE.get() else { return };
    // SAFETY: caller guarantees `phase + table.range_at` holds two `u32` words.
    let pair = unsafe { ((phase + table.range_at) as *const [u32; 2]).read_unaligned() };
    RANGE[0].store(pair[0], Relaxed);
    RANGE[1].store(pair[1], Relaxed);
}

/// Returns a synthetic base pointer such that `base + range_at` points to the
/// snapshotted pair.
pub fn read() -> usize {
    let range_at = TABLE.get().map_or(0, |t| t.range_at);
    (RANGE.as_ptr() as usize).wrapping_sub(range_at)
}
