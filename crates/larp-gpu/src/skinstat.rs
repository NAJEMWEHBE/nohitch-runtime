//! Generic unordered-access texture read/write diagnostic telemetry stub.
//!
//! No game-specific texture dimensions, formats, or content markers are
//! included in this clean-room public export.

use windows::Win32::Graphics::Direct3D12::D3D12_RESOURCE_DESC;

/// Records a shader read of a resource (no-op in clean-room export).
pub(crate) fn read(_resource: usize, _desc: &D3D12_RESOURCE_DESC) {}

/// Records an unordered-access write to a resource (no-op in clean-room export).
pub(crate) fn written(_resource: usize, _desc: &D3D12_RESOURCE_DESC) {}

/// Emits a per-frame summary line (no-op in clean-room export).
pub(crate) fn line(_frames: f64) {}
