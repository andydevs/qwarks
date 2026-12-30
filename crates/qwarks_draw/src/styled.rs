//! Pairs a [`Shape`] with the [`Style`] used to paint it.

use crate::shape::Shape;
use crate::{Canvas, Draw};

/// Generates an inherent `into_styled` method on a shape, as a chainable alias for
/// `Into<Styled<_>>::into` that callers can use without importing a trait.
///
/// # Parameters
/// - `$shape`: name of the type to add the method to. It must implement [`Shape`].
/// - `<'a, ...>`: the type's lifetime parameters, if it has any.
macro_rules! gen_into_styled {
    ($shape:ident $(<$($lt:lifetime),+>)?) => {
        impl $(<$($lt),+>)? $shape $(<$($lt),+>)? {
            /// Wraps this shape in a [`Styled`](crate::Styled) with the default
            /// [`Style`](crate::Style), ready to be configured and drawn.
            ///
            /// # Returns
            /// A [`Styled`](crate::Styled) that owns this shape.
            pub fn into_styled(self) -> $crate::Styled<Self> {
                self.into()
            }
        }
    };
}

pub(crate) use gen_into_styled;

/// Stroke and fill appearance applied when drawing a [`Styled`] shape.
///
/// A `None` stroke or fill means the shape is not stroked or filled.
pub struct Style {
    /// Stroke color, or `None` to leave the shape unstroked.
    stroke: Option<String>,
    /// Fill color, or `None` to leave the shape unfilled.
    fill: Option<String>,
    /// Stroke width in pixels. Unused when `stroke` is `None`.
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

/// A shape paired with the [`Style`] it should be drawn with.
pub struct Styled<S: Shape> {
    /// The geometry to paint.
    shape: S,
    /// How to paint `shape`.
    style: Style,
}

impl<S: Shape> From<S> for Styled<S> {
    /// Wraps `shape` with the default [`Style`]. Equivalent to [`Styled::new`].
    ///
    /// # Parameters
    /// - `shape`: the shape to style.
    ///
    /// # Returns
    /// A [`Styled`] wrapping `shape` with the default style.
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

    /// Sets the stroke color.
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

    /// Sets the stroke width.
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

    /// Sets the fill color.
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
    /// Applies this wrapper's [`Style`] to the canvas context, traces the wrapped shape as a new
    /// path, then fills and strokes it. The fill is painted first so it does not cover the stroke.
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
