//! qwarks_draw — a Rust/WebAssembly canvas drawing library for the browser.
//!
//! Compiled to WASM via `wasm-bindgen`, this crate exposes drawing primitives
//! that operate on the HTML5 Canvas API through `web-sys`.
//!
//! - [`Canvas`] wraps a `<canvas>` element and its 2D rendering context.
//! - [`Shape`] is geometry that can add itself to a canvas path.
//! - [`Circle`], [`Line`], [`Polyline`] and [`Rect`] are [`Shape`] primitives.
//! - [`Styled`] pairs a [`Shape`] with a [`Style`] so it can be drawn.
//! - [`Draw`] is implemented by anything that can render itself onto a [`Canvas`].

mod canvas;
mod draw;
mod primitives;

pub use canvas::Canvas;
pub use draw::Draw;
pub use primitives::{Circle, Line, Polyline, Rect, Shape, Style, Styled};
