//! A native D3D12 renderer with Skia-compatible drawing data types.
//!
//! The renderer never creates a Skia GPU context. Skia is used for CPU-side data such as paths,
//! images, fonts, and codecs; command recording and GPU execution belong to this module.

mod api;
mod config;
mod core;
mod effects;
mod error;
mod image;
pub mod skia;
mod surface;
mod text;

#[cfg(all(feature = "renderer", target_os = "windows"))]
mod backend;

pub use api::{Canvas, Frame, Renderer, WindowTarget};
pub use config::{AdapterPreference, PresentMode, RendererOptions, TargetOptions};
pub use core::{BlendMode, Color, DrawCommand, Paint, Point, Rect, Size};
pub use effects::{Blur, BlurQuality, SkslEffect};
pub use error::{RenderError, RenderResult};
pub use image::{ImageId, ImageSource};
pub use surface::{NativeSurface, SURFACE_TAG_DCOMP_VISUAL, SURFACE_TAG_WIN32_HWND};
pub use text::{FontId, TextRun};
