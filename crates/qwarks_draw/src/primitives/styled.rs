//! Pairs a [`Shape`] with the [`Style`] used to paint it.

use crate::{Canvas, Draw, Shape};

/// Stroke and fill appearance applied when drawing a [`Styled`] shape.
///
/// A `None` stroke or fill means the shape is not stroked or filled.
pub struct Style {
    stroke: Option<String>,
    fill: Option<String>,
    line_width: f64,
}

impl Default for Style {
    /// Returns the default style: a solid black stroke, 1 pixel wide, with no fill.
    fn default() -> Self {
        Self {
            stroke: Some(String::from("black")),
            fill: None,
            line_width: 1.0,
        }
    }
}

/// A [`Shape`] paired with the [`Style`] it should be drawn with.
pub struct Styled<S: Shape> {
    shape: S,
    style: Style,
}

impl<S: Shape> From<S> for Styled<S> {
    fn from(shape: S) -> Self {
        Self { shape, style: Style::default() }
    }
}

impl<S: Shape> Styled<S> {
    /// Wraps `shape` with the default [`Style`].
    ///
    /// # Parameters
    /// - `shape`: the shape to style.
    ///
    /// # Returns
    /// A [`Styled`] wrapping `shape` with the default style.
    pub fn new(shape: S) -> Self {
        let style = Style::default();
        Self { shape, style }
    }

    /// Sets the `stroke`.
    ///
    /// # Parameters
    /// - `stroke`: any color string accepted by `CanvasRenderingContext2d`'s stroke style (e.g. a
    ///   CSS color name or hex code).
    ///
    /// # Returns
    /// `Self`, for method chaining.
    pub fn stroke(mut self, stroke: &str) -> Self {
        self.style.stroke = Some(stroke.into());
        self
    }

    /// Removes the stroke, so only the fill is painted.
    ///
    /// # Returns
    /// `Self`, for method chaining.
    pub fn no_stroke(mut self) -> Self {
        self.style.stroke = None;
        self
    }

    /// Sets the `line_width`.
    ///
    /// # Parameters
    /// - `line_width`: the line width in pixels.
    ///
    /// # Returns
    /// `Self`, for method chaining.
    pub fn line_width(mut self, line_width: f64) -> Self {
        self.style.line_width = line_width;
        self
    }

    /// Sets the `fill`.
    ///
    /// # Parameters
    /// - `fill`: any color string accepted by `CanvasRenderingContext2d`'s fill style (e.g. a
    ///   CSS color name or hex code).
    ///
    /// # Returns
    /// `Self`, for method chaining.
    pub fn fill(mut self, fill: &str) -> Self {
        self.style.fill = Some(fill.into());
        self
    }
}

impl<S: Shape> Draw for Styled<S> {
    /// Traces the wrapped shape as a new path, then fills and strokes it according to this
    /// wrapper's [`Style`]. The fill is painted first so it does not cover the stroke.
    ///
    /// # Side Effects
    /// Calls `save`/`restore` on `canvas`'s 2D rendering context around the drawing, replacing
    /// its current path. Style changes do not outlive this call.
    fn draw(&self, canvas: &Canvas) {
        let ctx = canvas.ctx();
        ctx.save();
        ctx.begin_path();
        if let Some(fill) = &self.style.fill {
            ctx.set_fill_style_str(fill);
        }
        if let Some(stroke) = &self.style.stroke {
            ctx.set_stroke_style_str(stroke);
            ctx.set_line_width(self.style.line_width);
        }
        self.shape.trace(canvas);
        if self.style.fill.is_some() {
            ctx.fill();
        }
        if self.style.stroke.is_some() {
            ctx.stroke();
        }
        ctx.restore();
    }
}
