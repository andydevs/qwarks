//! An axis-aligned rectangle primitive.

use crate::shape::Shape;
use crate::styled::gen_into_styled;
use crate::Canvas;

/// A rectangle defined by its top-left corner and dimensions.
pub struct Rect {
    /// The top-left corner's x-coordinate.
    x: f64,
    /// The top-left corner's y-coordinate.
    y: f64,
    /// The width, in pixels.
    width: f64,
    /// The height, in pixels.
    height: f64,
}

impl Rect {
    /// Creates a rectangle with its top-left corner at `(x, y)` and the given dimensions.
    ///
    /// # Parameters
    /// - `x`: the top-left corner's x-coordinate.
    /// - `y`: the top-left corner's y-coordinate.
    /// - `width`: the rectangle's width, in pixels.
    /// - `height`: the rectangle's height, in pixels.
    ///
    /// # Returns
    /// The new [`Rect`].
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height }
    }
}

gen_into_styled!(Rect);

impl Shape for Rect {
    /// Traces the rectangle's outline.
    ///
    /// # Side Effects
    /// Issues a `rect` call on `canvas`'s 2D rendering context.
    fn trace(&self, canvas: &Canvas) {
        canvas.ctx().rect(self.x, self.y, self.width, self.height);
    }
}
