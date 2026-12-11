/// A renderer-owned font handle.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FontId(pub(crate) u64);

/// A shaped text run ready for glyph atlas upload.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    /// UTF-8 text used to create the run.
    pub text: String,
    /// Font size in physical pixels.
    pub size: f32,
}
