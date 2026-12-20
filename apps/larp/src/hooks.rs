//! Clean-room runtime hook installer stubs.
//!
//! This public export contains no title-specific hook implementations, struct
//! offsets, vtable slots, or game-internal symbols. Every installer is a no-op
//! preserving only the interface called by `run.rs`.

pub fn constant_uploads(_blake3_hex: &str, _base: usize) {}

pub fn capacities(_blake3_hex: &str, _base: usize) {}

pub fn streamed_final(_blake3_hex: &str, _base: usize) {}

pub fn stream_pager(_blake3_hex: &str, _base: usize, _budget: Option<u64>) -> Result<(), String> {
    Ok(())
}

pub fn render_phases(_blake3_hex: &str, _base: usize) {}

pub fn render_phases_create(_blake3_hex: &str, _base: usize) {}

pub fn reflex(_blake3_hex: &str, _base: usize) {}

pub fn global_tables(_blake3_hex: &str, _base: usize) {}

pub fn descriptor_tables(_blake3_hex: &str, _base: usize) {}

pub fn wcheap_final(_blake3_hex: &str, _base: usize) {}

pub fn camera_source(_blake3_hex: &str, _base: usize) -> bool {
    false
}

pub fn upscaler_mode(_base: usize, _mode: &larp_game::hooks::UpscalerMode) -> bool {
    false
}

pub fn bvh_memory(_blake3_hex: &str, _base: usize) -> bool {
    false
}

pub fn view_pool_free(_blake3_hex: &str, _base: usize) {}

pub fn stream_band_choice(_blake3_hex: &str, _base: usize) {}

pub fn height_bounds(_blake3_hex: &str, _base: usize) {}

pub fn settings(_blake3_hex: &str, _base: usize) {}

#[cfg(feature = "diagnostics")]
pub fn mip_counts(_blake3_hex: &str, _base: usize) {}

pub fn video_planes(_blake3_hex: &str, _base: usize) {}

#[cfg(feature = "diagnostics")]
pub fn speech(_blake3_hex: &str, _base: usize) {}
