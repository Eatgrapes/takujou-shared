use super::{Color, Paint, Point, Rect};

/// Commands recorded by [`crate::renderer::Canvas`].
#[derive(Clone, Debug, PartialEq)]
pub enum DrawCommand {
    /// Clears the current render target.
    Clear(Color),
    /// Draws an axis-aligned rectangle.
    Rect {
        /// Rectangle geometry.
        rect: Rect,
        /// Paint state.
        paint: Paint,
    },
    /// Draws a line segment.
    Line {
        /// Segment start point.
        start: Point,
        /// Segment end point.
        end: Point,
        /// Stroke width in physical pixels.
        width: f32,
        /// Paint state.
        paint: Paint,
    },
}
