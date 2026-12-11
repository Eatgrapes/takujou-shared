use thiserror::Error;

/// Errors returned by the renderer.
#[derive(Debug, Error)]
pub enum RenderError {
    /// The requested renderer is unavailable on this platform.
    #[error("the D3D12 renderer is only available on Windows")]
    UnsupportedPlatform,
    /// The requested feature is not available on the selected adapter.
    #[error("unsupported renderer feature: {0}")]
    UnsupportedFeature(&'static str),
    /// A Windows or DXGI operation failed.
    #[cfg(target_os = "windows")]
    #[error("{operation} failed: {source}")]
    Windows {
        /// Operation that failed.
        operation: &'static str,
        /// Underlying Windows error.
        #[source]
        source: windows::core::Error,
    },
    /// A renderer invariant was violated by the caller.
    #[error("invalid renderer state: {0}")]
    InvalidState(&'static str),
    /// A target or resource has an invalid size.
    #[error("invalid size {width}x{height}")]
    InvalidSize {
        /// Requested width in pixels.
        width: u32,
        /// Requested height in pixels.
        height: u32,
    },
    /// The GPU device was removed or reset.
    #[error("D3D12 device was removed: {0}")]
    DeviceRemoved(String),
    /// Shader compilation failed.
    #[error("shader compilation failed: {0}")]
    ShaderCompilation(String),
    /// GPU memory allocation failed.
    #[error("GPU allocation failed: {0}")]
    Allocation(String),
}

/// Result type used by renderer APIs.
pub type RenderResult<T> = Result<T, RenderError>;

#[cfg(all(feature = "renderer", target_os = "windows"))]
impl From<windows::core::Error> for RenderError {
    fn from(source: windows::core::Error) -> Self {
        Self::Windows {
            operation: "Windows operation",
            source,
        }
    }
}
