//! Defines the [`Shape`] trait implemented by every geometric primitive.

use crate::{Canvas, Styled};

/// Geometry that can add itself to a [`Canvas`]'s current path.
///
/// A shape carries no appearance. Wrap it in [`Styled`](crate::Styled) to draw it.
pub trait Shape {
    /// Adds this shape to `canvas`'s current path, without painting it.
    ///
    /// # Parameters
    /// - `canvas`: the [`Canvas`] whose path to extend.
    ///
    /// # Side Effects
    /// Issues path calls against `canvas`'s 2D rendering context. It does not begin a new path,
    /// fill, or stroke.
    fn trace(&self, canvas: &Canvas);

    fn into_styled(self) -> Styled<Self>
    where
        Self: Sized,
    {
        Styled::<Self>::from(self)
    }
}
