//! Generic build-hook descriptor types.
//!
//! This clean-room public export ships only minimal generic structs and an
//! empty hook table. No game-specific function names, offsets, vtable slots,
//! instruction prologues, or binary addresses are included.

/// Describes a single hook entry point for a generic build profile.
#[derive(Debug, Clone, Copy)]
pub struct HookSpec {
    /// Logical identifier for the hook slot.
    pub name: &'static str,
    /// Relative virtual address within the target image.
    pub rva: usize,
    /// Expected prologue bytes verified before patching.
    pub prologue: &'static [u8],
}

/// Generic upscaler mode selection hook descriptor.
#[derive(Debug, Clone, Copy)]
pub struct UpscalerMode {
    pub hook: HookSpec,
}

/// Generic settings manager layout descriptor consumed by `larp_hle::settings`.
#[derive(Debug, Clone, Copy)]
pub struct SettingsManager {
    pub pending_flag_at: usize,
    pub restart_flag_at: usize,
    pub current_at: usize,
    pub set_slot: usize,
}

/// Generic synchronized height-bounds snapshot descriptor.
#[derive(Debug, Clone, Copy)]
pub struct HeightBounds {
    pub range_at: usize,
}

/// Hook configuration for a single build profile.
#[derive(Debug, Clone, Copy)]
pub struct Hooks {
    /// BLAKE3 hex digest of the executable image.
    pub blake3: &'static str,
    pub entries: &'static [HookSpec],
    pub upscaler_mode: Option<UpscalerMode>,
    pub settings: Option<SettingsManager>,
    pub height_bounds: Option<HeightBounds>,
}

/// Empty hook table shipped in this clean-room public export.
pub const HOOKS: &[Hooks] = &[];

/// Looks up the hook table for an executable identified by `blake3_hex`.
pub fn hooks(blake3_hex: &str) -> Option<&'static Hooks> {
    HOOKS
        .iter()
        .find(|h| h.blake3.eq_ignore_ascii_case(blake3_hex))
}
