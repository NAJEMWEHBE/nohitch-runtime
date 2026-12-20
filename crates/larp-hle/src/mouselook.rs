//! Clean-room mouselook and menu-cursor hook interface.
//!
//! This public export ships without title-specific build hashes, RVAs,
//! instruction prologues, or UI component identifiers. All lookup and hook
//! entry points remain inactive for unknown builds.

use crate::modules::gameinput::menumouse::UiMode;

/// Build hash supported by this export (empty: no title-specific build data included).
pub const BUILD: &str = "";

/// Whether a native look hook is currently installed.
pub fn installed() -> bool {
    false
}

/// Attempts to install the look hook for `blake3_hex` at `base`.
///
/// No-op when no build-specific definition matches `blake3_hex`.
pub fn install_for(_blake3_hex: &str, _base: usize) {}

/// Installs a native look hook for a supported mapped image at `base`.
///
/// No-op in this clean-room build because no title-specific offsets are included.
///
/// # Safety
/// Caller must ensure `base` refers to a valid mapped image when using a
/// build-specific profile.
pub unsafe fn install(_base: usize, _sensitivity: Option<f32>, _invert_y: bool, _menus: bool) {}

/// Whether the mouse is currently captured for native camera look.
pub fn captured() -> bool {
    false
}

/// Updates mouse capture state for `hwnd`.
pub fn set_captured(_hwnd: *mut std::ffi::c_void, _on: bool) {}

/// Processes raw mouse window messages for camera look.
pub fn window_message(_hwnd: *mut std::ffi::c_void, _message: u32, _lparam: isize) {}

/// Whether a radial selection wheel is currently active.
pub fn radial_wheel_active() -> bool {
    false
}

/// Returns a static label if a menu or pause screen is active.
pub fn menu_or_paused() -> Option<&'static str> {
    None
}

/// Current mouse interaction mode (world, menu, or map).
pub fn ui_mode() -> UiMode {
    UiMode::None
}

/// Whether map wheel zooming about the cursor is hooked.
pub fn map_zoom_hooked() -> bool {
    false
}

/// Whether the full-screen map view is currently active.
pub fn map_active() -> bool {
    false
}
