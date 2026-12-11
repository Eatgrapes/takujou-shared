use super::Canvas;
use crate::renderer::error::{RenderError, RenderResult};

#[cfg(all(feature = "renderer", target_os = "windows"))]
use crate::renderer::backend::d3d12::D3D12Frame;

/// A frame acquired from a window target.
pub struct Frame {
    canvas: Canvas,
    #[cfg(all(feature = "renderer", target_os = "windows"))]
    backend: Option<D3D12Frame>,
}

impl Frame {
    #[cfg(all(feature = "renderer", target_os = "windows"))]
    pub(crate) fn new(backend: D3D12Frame) -> Self {
        Self {
            canvas: Canvas::new(),
            backend: Some(backend),
        }
    }

    /// Returns the command recorder for this frame.
    pub fn canvas(&mut self) -> &mut Canvas {
        &mut self.canvas
    }

    /// Submits the frame and presents it.
    pub fn present(self) -> RenderResult<()> {
        #[cfg(all(feature = "renderer", target_os = "windows"))]
        {
            let Frame { canvas, backend } = self;
            let backend =
                backend.ok_or(RenderError::InvalidState("frame was already submitted"))?;
            backend.submit(canvas.commands())
        }

        #[cfg(not(all(feature = "renderer", target_os = "windows")))]
        {
            let _ = self;
            Err(RenderError::UnsupportedPlatform)
        }
    }
}
