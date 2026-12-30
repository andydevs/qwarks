//! A circle primitive.

use crate::{Canvas, Shape};
use std::f64::consts::TAU;

/// A circle defined by a center point and radius.
pub struct Circle {
    cx: f64,
    cy: f64,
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

impl Shape for Circle {
    /// Traces a full circular path.
    ///
    /// # Side Effects
    /// Issues `moveTo`/`arc` calls on `canvas`'s 2D rendering context.
    fn trace(&self, canvas: &Canvas) {
        // Move to the arc's start so no line joins it to an earlier subpath.
        canvas.ctx().move_to(self.cx + self.radius, self.cy);
        canvas
            .ctx()
            .arc(self.cx, self.cy, self.radius, 0.0, TAU)
            .expect("CIRCLE DRAW FAILED");
    }
}
