//! qwarks_draw — a Rust/WebAssembly canvas drawing library for the browser.
//!
//! Compiled to WASM via `wasm-bindgen`, this crate exposes drawing primitives
//! that operate on the HTML5 Canvas API through `web-sys`.
//!
//! - [`Canvas`] wraps a `<canvas>` element and its 2D rendering context.
//! - [`Draw`] is implemented by anything that can render itself onto a [`Canvas`].
//! - [`Polyline`] is a connected-line-segment [`Draw`] primitive.
//! - [`Circle`] is a fillable/strokeable circle [`Draw`] primitive.
//! - [`Line`] is a single-segment [`Draw`] primitive.
//! - [`Rect`] is a fillable/strokeable axis-aligned rectangle [`Draw`] primitive.
//! - [`Styled`] adds chainable stroke and fill styling on top of a [`Draw`] primitive,
//!   using the values held in a [`Style`].

mod canvas;
mod draw;
mod macros;
mod primitives;
mod styled;

pub use canvas::Canvas;
pub use draw::Draw;
pub use primitives::{Circle, Line, Polyline, Rect};
pub use styled::{Style, Styled};
