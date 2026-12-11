use super::Frame;
#[cfg(all(feature = "renderer", target_os = "windows"))]
use crate::renderer::config::TargetOptions;
use crate::renderer::error::RenderResult;
#[cfg(all(feature = "renderer", target_os = "windows"))]
use crate::renderer::surface::NativeSurface;

#[cfg(all(feature = "renderer", target_os = "windows"))]
use crate::renderer::backend::d3d12::{D3D12Device, D3D12Target};

/// A D3D12 swap-chain target attached to a Win32 window.
pub struct WindowTarget {
    #[cfg(all(feature = "renderer", target_os = "windows"))]
    backend: D3D12Target,
}

impl WindowTarget {
    #[cfg(all(feature = "renderer", target_os = "windows"))]
    pub(crate) fn new(
        device: D3D12Device,
        surface: NativeSurface,
        options: TargetOptions,
    ) -> RenderResult<Self> {
        Ok(Self {
            backend: D3D12Target::new(device, surface, options)?,
        })
    }

    /// Acquires the next back buffer and starts recording a frame.
    pub fn begin_frame(&mut self) -> RenderResult<Frame> {
        #[cfg(all(feature = "renderer", target_os = "windows"))]
        {
            self.backend.begin_frame().map(Frame::new)
        }

        #[cfg(not(all(feature = "renderer", target_os = "windows")))]
        {
            Err(crate::renderer::error::RenderError::UnsupportedPlatform)
        }
    }

    /// Requests a new physical size for the target.
    #[cfg(all(feature = "renderer", target_os = "windows"))]
    pub fn resize(&mut self, width: u32, height: u32) -> RenderResult<()> {
        self.backend.resize(width, height)
    }
}
