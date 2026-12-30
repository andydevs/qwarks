//! A single straight line segment primitive.

use crate::shape::Shape;
use crate::styled::gen_into_styled;
use crate::Canvas;

/// A straight line segment between two points.
pub struct Line {
    /// The `(x, y)` coordinates of the first endpoint.
    start: (f64, f64),
    /// The `(x, y)` coordinates of the second endpoint.
    end: (f64, f64),
}

impl Line {
    /// Creates a line segment from `start` to `end`.
    ///
    /// # Parameters
    /// - `start`: the `(x, y)` coordinates of the segment's first endpoint.
    /// - `end`: the `(x, y)` coordinates of the segment's second endpoint.
    ///
    /// # Returns
    /// A [`Line`] spanning the two points.
    pub fn new(start: (f64, f64), end: (f64, f64)) -> Self {
        Self { start, end }
    }
}

gen_into_styled!(Line);

impl Shape for Line {
    /// Traces a path from this line's start point to its end point.
    ///
    /// # Side Effects
    /// Issues `moveTo`/`lineTo` calls on `canvas`'s 2D rendering context.
    fn trace(&self, canvas: &Canvas) {
        canvas.ctx().move_to(self.start.0, self.start.1);
        canvas.ctx().line_to(self.end.0, self.end.1);
    }
}
