//! A multi-point connected line segment primitive.

use crate::shape::Shape;
use crate::styled::gen_into_styled;
use crate::Canvas;

/// A connected sequence of line segments defined by an ordered list of points.
///
/// Borrows its points rather than owning them, since polylines are typically
/// constructed immediately before being drawn and discarded afterward.
pub struct Polyline<'a> {
    /// The `(x, y)` coordinates to connect, in drawing order.
    points: &'a [(f64, f64)],
    /// Whether the last point connects back to the first.
    closed: bool,
}

impl<'a> Polyline<'a> {
    /// Creates a polyline from an ordered slice of points.
    ///
    /// # Parameters
    /// - `points`: the `(x, y)` coordinates to connect, in drawing order.
    ///
    /// # Returns
    /// A [`Polyline`] borrowing `points`, open (not closed) by default.
    pub fn new(points: &'a [(f64, f64)]) -> Self {
        Self { points, closed: false }
    }
}

impl<'a> Polyline<'a> {
    /// Sets whether the path is closed.
    ///
    /// # Parameters
    /// - `closed`: if `true`, the path connects the last point back to the first.
    ///
    /// # Returns
    /// `Self`, for method chaining.
    pub fn closed(mut self, closed: bool) -> Self {
        self.closed = closed;
        self
    }
}

gen_into_styled!(Polyline<'a>);

impl<'a> Shape for Polyline<'a> {
    /// Traces a single connected path through this polyline's points. If [`closed`](Polyline::closed)
    /// was set, the path is closed back to its first point.
    ///
    /// # Side Effects
    /// Issues `moveTo`/`lineTo`/`closePath` calls on `canvas`'s 2D rendering context. Does nothing if
    /// the polyline has no points.
    fn trace(&self, canvas: &Canvas) {
        let Some(((x0, y0), rest)) = self.points.split_first() else {
            return;
        };
        canvas.ctx().move_to(*x0, *y0);
        for (x, y) in rest {
            canvas.ctx().line_to(*x, *y);
        }
        if self.closed {
            canvas.ctx().close_path();
        }
    }
}
