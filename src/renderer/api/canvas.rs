use crate::renderer::core::{Color, DrawCommand, Paint, Point, Rect};

/// A command recorder for one frame.
pub struct Canvas {
    commands: Vec<DrawCommand>,
}

impl Canvas {
    #[cfg(all(feature = "renderer", target_os = "windows"))]
    pub(crate) fn new() -> Self {
        Self {
            commands: Vec::with_capacity(128),
        }
    }

    /// Clears the target with `color`.
    pub fn clear(&mut self, color: Color) {
        self.commands.push(DrawCommand::Clear(color));
    }

    /// Records an axis-aligned rectangle.
    pub fn draw_rect(&mut self, rect: Rect, paint: Paint) {
        self.commands.push(DrawCommand::Rect { rect, paint });
    }

    /// Records a line segment.
    pub fn draw_line(&mut self, start: Point, end: Point, width: f32, paint: Paint) {
        self.commands.push(DrawCommand::Line {
            start,
            end,
            width,
            paint,
        });
    }

    #[cfg(all(feature = "renderer", target_os = "windows"))]
    pub(crate) fn commands(&self) -> &[DrawCommand] {
        &self.commands
    }
}
