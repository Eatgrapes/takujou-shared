/// An RGBA color stored as premultiplied floating-point components.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    /// Red component in the `0.0..=1.0` range.
    pub red: f32,
    /// Green component in the `0.0..=1.0` range.
    pub green: f32,
    /// Blue component in the `0.0..=1.0` range.
    pub blue: f32,
    /// Alpha component in the `0.0..=1.0` range.
    pub alpha: f32,
}

impl Color {
    /// A transparent color.
    pub const TRANSPARENT: Self = Self::rgba(0.0, 0.0, 0.0, 0.0);
    /// An opaque black color.
    pub const BLACK: Self = Self::rgba(0.0, 0.0, 0.0, 1.0);
    /// An opaque white color.
    pub const WHITE: Self = Self::rgba(1.0, 1.0, 1.0, 1.0);

    /// Creates an RGBA color and clamps its components to the valid range.
    pub const fn rgba(red: f32, green: f32, blue: f32, alpha: f32) -> Self {
        Self {
            red: clamp(red),
            green: clamp(green),
            blue: clamp(blue),
            alpha: clamp(alpha),
        }
    }

    /// Creates an opaque color from 8-bit RGBA components.
    pub const fn from_rgba8(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self::rgba(
            red as f32 / 255.0,
            green as f32 / 255.0,
            blue as f32 / 255.0,
            alpha as f32 / 255.0,
        )
    }
}

const fn clamp(value: f32) -> f32 {
    if value < 0.0 {
        0.0
    } else if value > 1.0 {
        1.0
    } else {
        value
    }
}

/// A two-dimensional point in physical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    /// Horizontal coordinate.
    pub x: f32,
    /// Vertical coordinate.
    pub y: f32,
}

/// A rectangle in physical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    /// Left coordinate.
    pub left: f32,
    /// Top coordinate.
    pub top: f32,
    /// Right coordinate.
    pub right: f32,
    /// Bottom coordinate.
    pub bottom: f32,
}

impl Rect {
    /// Creates a rectangle from its edges.
    pub const fn from_edges(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    /// Returns the rectangle width.
    pub const fn width(self) -> f32 {
        self.right - self.left
    }

    /// Returns the rectangle height.
    pub const fn height(self) -> f32 {
        self.bottom - self.top
    }
}

/// A target size in physical pixels.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Size {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
}

/// Source-over and common Porter-Duff blend modes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BlendMode {
    /// Source-over compositing.
    #[default]
    SourceOver,
    /// Replace the destination with the source.
    Source,
    /// Add source and destination components.
    Plus,
}

/// Paint state used by a draw command.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Paint {
    /// Paint color.
    pub color: Color,
    /// Blend mode.
    pub blend_mode: BlendMode,
}

impl Default for Paint {
    fn default() -> Self {
        Self {
            color: Color::WHITE,
            blend_mode: BlendMode::SourceOver,
        }
    }
}

impl Paint {
    /// Creates a solid source paint suitable for the renderer's opaque fast paths.
    pub const fn solid(color: Color) -> Self {
        Self {
            color,
            blend_mode: BlendMode::Source,
        }
    }
}
