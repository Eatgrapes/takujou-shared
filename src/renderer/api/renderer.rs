#[cfg(all(feature = "renderer", target_os = "windows"))]
use super::WindowTarget;
use crate::renderer::config::RendererOptions;
use crate::renderer::error::RenderResult;
#[cfg(all(feature = "renderer", target_os = "windows"))]
use crate::renderer::surface::NativeSurface;

#[cfg(all(feature = "renderer", target_os = "windows"))]
use crate::renderer::backend::d3d12::D3D12Device;

/// The renderer device and its D3D12 queues.
pub struct Renderer {
    #[cfg(all(feature = "renderer", target_os = "windows"))]
    device: D3D12Device,
}

impl Renderer {
    /// Creates a renderer with the default device options.
    pub fn new() -> RenderResult<Self> {
        Self::with_options(RendererOptions::default())
    }

    /// Creates a renderer with explicit device options.
    pub fn with_options(options: RendererOptions) -> RenderResult<Self> {
        #[cfg(all(feature = "renderer", target_os = "windows"))]
        {
            Ok(Self {
                device: D3D12Device::new(options)?,
            })
        }

        #[cfg(not(all(feature = "renderer", target_os = "windows")))]
        {
            let _ = options;
            Err(crate::renderer::error::RenderError::UnsupportedPlatform)
        }
    }

    /// Creates a swap-chain target for a Win32 window.
    #[cfg(all(feature = "renderer", target_os = "windows"))]
    pub fn create_window_target(
        &self,
        hwnd: windows::Win32::Foundation::HWND,
        options: crate::renderer::config::TargetOptions,
    ) -> RenderResult<WindowTarget> {
        self.create_target(
            NativeSurface::from_win32_hwnd(hwnd.0 as usize, None),
            options,
        )
    }

    /// Creates a target from an HWND or DirectComposition visual surface.
    #[cfg(all(feature = "renderer", target_os = "windows"))]
    pub fn create_target(
        &self,
        surface: NativeSurface,
        options: crate::renderer::config::TargetOptions,
    ) -> RenderResult<WindowTarget> {
        WindowTarget::new(self.device.clone(), surface, options)
    }
}
