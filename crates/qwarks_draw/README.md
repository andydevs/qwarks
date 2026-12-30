# qwarks_draw

A small HTML canvas drawing library for Rust WebAssembly, with circle, line,
polyline and rectangle shapes and chainable styling.

## Installation

Inside the qwarks workspace, add the workspace dependency:

```toml
[dependencies]
qwarks_draw.workspace = true
```

From another project, depend on it via git:

```toml
[dependencies]
qwarks_draw = { git = "https://github.com/andydevs/qwarks" }
```

The crate targets `wasm32-unknown-unknown` and must run in a browser.

## Usage

Bind a `Canvas` to a `<canvas>` element, then draw shapes onto it:

```rust,no_run
use qwarks_draw::{Canvas, Circle, Draw, Line, Polyline, Rect, Styled};

let canvas = Canvas::from_selector("#scene").expect("Can't make canvas");
canvas.clear();

// Shapes are stroked by default
Line::new((10.0, 10.0), (100.0, 10.0)).draw(&canvas);
Polyline::new(&[(10.0, 20.0), (50.0, 60.0), (90.0, 20.0)])
    .closed(true)
    .draw(&canvas);

// Filling is opt-in on circles and rectangles
let circle = Circle::new(60.0, 100.0, 20.0).fill(true);

// Wrap a shape in `Styled` to choose colors and line width
Styled::new(circle).fill("orange").stroke("navy").line_width(3.0).draw(&canvas);
Styled::new(Rect::new(100.0, 80.0, 40.0, 40.0)).stroke("red").draw(&canvas);
```

To make your own drawable type, implement `Draw`:

```rust,no_run
use qwarks_draw::{Canvas, Circle, Draw};

struct Dot(f64, f64);

impl Draw for Dot {
    fn draw(&self, canvas: &Canvas) {
        Circle::new(self.0, self.1, 2.0).fill(true).draw(canvas);
    }
}
```
