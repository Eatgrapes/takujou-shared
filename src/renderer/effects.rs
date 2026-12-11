use crate::renderer::error::{RenderError, RenderResult};

/// Quality level used by the renderer's blur passes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BlurQuality {
    /// One downsampled separable pass.
    Low,
    /// Two downsampled passes.
    #[default]
    Balanced,
    /// Full-resolution separable passes.
    High,
}

/// A blur effect executed by the native D3D12 pipeline.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blur {
    /// Gaussian-equivalent radius in physical pixels.
    pub radius: f32,
    /// Blur quality.
    pub quality: BlurQuality,
}

impl Blur {
    /// Creates a blur effect after validating its radius.
    pub fn new(radius: f32, quality: BlurQuality) -> RenderResult<Self> {
        if !radius.is_finite() || radius < 0.0 {
            return Err(RenderError::InvalidState(
                "blur radius must be finite and non-negative",
            ));
        }
        Ok(Self { radius, quality })
    }
}

/// A compiled SkSL effect description.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkslEffect {
    source: String,
}

impl SkslEffect {
    /// Creates an effect from SkSL source.
    pub fn from_source(source: impl Into<String>) -> RenderResult<Self> {
        let source = source.into();
        if source.trim().is_empty() {
            return Err(RenderError::ShaderCompilation(
                "SkSL source is empty".to_string(),
            ));
        }
        skia_safe::RuntimeEffect::make_for_shader(&source, None)
            .map_err(RenderError::ShaderCompilation)?;
        Ok(Self { source })
    }

    /// Returns the original SkSL source.
    pub fn source(&self) -> &str {
        &self.source
    }
}
