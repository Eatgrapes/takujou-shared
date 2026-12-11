//! CPU-side Skia types used by the renderer.

/// Skia CPU-side types exposed by the shared renderer.
pub use skia_safe::{
    BlendMode as SkiaBlendMode, Canvas as SkiaCanvas, Color, Color4f, ColorFilter, Data, Font,
    Image, ImageFilter, ImageInfo, MaskFilter, Matrix, Paint, Path, PathEffect, Picture,
    PictureRecorder, Point as SkiaPoint, RRect, Rect as SkiaRect, RuntimeEffect, SamplingOptions,
    Shader, Surface as SkiaSurface, TextBlob, Typeface,
};
