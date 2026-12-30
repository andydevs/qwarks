//! A circle primitive.

use crate::shape::Shape;
use crate::styled::gen_into_styled;
use crate::Canvas;
use std::f64::consts::TAU;

/// A circle defined by a center point and radius.
pub struct Circle {
    /// The center point's x-coordinate.
    cx: f64,
    /// The center point's y-coordinate.
    cy: f64,
    /// The radius, in pixels.
    radius: f64,
}

impl Circle {
    /// Creates a circle centered at `(cx, cy)` with the given `radius`.
    ///
    /// # Parameters
    /// - `cx`: the center point's x-coordinate.
    /// - `cy`: the center point's y-coordinate.
    /// - `radius`: the circle's radius, in pixels.
    ///
    /// # Returns
    /// The new [`Circle`].
    pub fn new(cx: f64, cy: f64, radius: f64) -> Self {
        Self { cx, cy, radius }
    }
}

gen_into_styled!(Circle);

impl Shape for Circle {
    /// Traces a full circular path.
    ///
    /// # Side Effects
    /// Issues `moveTo`/`arc` calls on `canvas`'s 2D rendering context.
    ///
    /// # Panics
    /// Panics if `arc` throws, which happens when the radius is negative.
    fn trace(&self, canvas: &Canvas) {
        // Move to the arc's start so no line joins it to an earlier subpath.
        canvas.ctx().move_to(self.cx + self.radius, self.cy);
        canvas
            .ctx()
            .arc(self.cx, self.cy, self.radius, 0.0, TAU)
            .expect("CIRCLE DRAW FAILED");
    }
}
