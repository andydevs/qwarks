//! qwarks_draw — a Rust/WebAssembly canvas drawing library for the browser.
//!
//! Compiled to WASM via `wasm-bindgen`, this crate exposes drawing primitives
//! that operate on the HTML5 Canvas API through `web-sys`.
//!
//! - [`Canvas`] wraps a `<canvas>` element and its 2D rendering context.
//! - [`Circle`], [`Line`], [`Polyline`] and [`Rect`] are shape primitives.
//! - [`Styled`] pairs a shape with a [`Style`] so it can be drawn.
//! - [`Draw`] is implemented by anything that can render itself onto a [`Canvas`].

mod canvas;
mod draw;
mod primitives;
mod shape;
mod styled;

pub use canvas::Canvas;
pub use draw::Draw;
pub use primitives::{Circle, Line, Polyline, Rect};
pub use styled::{Style, Styled};
