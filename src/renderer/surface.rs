use std::any::Any;
use std::sync::Arc;

/// Surface tag for a native Win32 window handle.
pub const SURFACE_TAG_WIN32_HWND: u32 = 1;
/// Surface tag for a DirectComposition visual and its owning device.
pub const SURFACE_TAG_DCOMP_VISUAL: u32 = 2;

/// An opaque native presentation surface.
#[derive(Clone)]
pub struct NativeSurface {
    tag: u32,
    handle: usize,
    device: usize,
    keepalive: Option<Arc<dyn Any + Send + Sync>>,
}

impl NativeSurface {
    /// Wraps a Win32 window handle.
    pub fn from_win32_hwnd(hwnd: usize, keepalive: Option<Arc<dyn Any + Send + Sync>>) -> Self {
        Self {
            tag: SURFACE_TAG_WIN32_HWND,
            handle: hwnd,
            device: 0,
            keepalive,
        }
    }

    /// Wraps a DirectComposition visual and its owning device.
    pub fn from_dcomp_visual(
        visual: usize,
        device: usize,
        keepalive: Option<Arc<dyn Any + Send + Sync>>,
    ) -> Self {
        Self {
            tag: SURFACE_TAG_DCOMP_VISUAL,
            handle: visual,
            device,
            keepalive,
        }
    }

    /// Returns the native surface tag.
    pub const fn tag(&self) -> u32 {
        self.tag
    }

    /// Returns the opaque native handle.
    pub const fn handle(&self) -> usize {
        self.handle
    }

    /// Returns the DirectComposition device handle, or zero for HWND surfaces.
    pub const fn device(&self) -> usize {
        self.device
    }

    /// Transfers the caller's lifetime guard to the renderer.
    pub fn into_keepalive(self) -> Option<Arc<dyn Any + Send + Sync>> {
        self.keepalive
    }
}
