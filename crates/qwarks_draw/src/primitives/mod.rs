//! Drawing building blocks: the [`Shape`] trait, its primitives ([`Polyline`], [`Circle`],
//! [`Line`], and [`Rect`]), and the [`Styled`] wrapper that paints them.

mod circle;
mod line;
mod polyline;
mod rect;
mod shape;
mod styled;

pub use circle::Circle;
pub use line::Line;
pub use polyline::Polyline;
pub use rect::Rect;
pub use shape::Shape;
pub use styled::{Style, Styled};
