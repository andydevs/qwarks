# qwarks_draw

A small drawing library for the HTML canvas, for Rust WebAssembly. Shapes describe geometry,
and a `Styled` wrapper decides how to paint them.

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

Bind a `Canvas` to a `<canvas>` element, then style and draw shapes:

```rust
use qwarks_draw::{Canvas, Circle, Draw, Line, Polyline, Rect, Styled};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
fn start() -> Result<(), JsValue> {
    let canvas = Canvas::from_selector("#my-canvas")?;
    canvas.clear();

    // Black 1px outline by default
    Styled::new(Circle::new(50.0, 50.0, 20.0)).draw(&canvas);

    // Filled, with no outline
    Styled::new(Rect::new(100.0, 30.0, 60.0, 40.0))
        .fill("#00aaff")
        .no_stroke()
        .draw(&canvas);

    // A thick red line
    Styled::new(Line::new((10.0, 100.0), (160.0, 100.0)))
        .stroke("red")
        .line_width(4.0)
        .draw(&canvas);

    // A closed triangle
    let points = [(50.0, 120.0), (90.0, 180.0), (10.0, 180.0)];
    Styled::new(Polyline::new(&points).closed(true))
        .draw(&canvas);

    Ok(())
}
```

| Shape      | Constructor                   |
| ---------- | ----------------------------- |
| `Circle`   | `new(cx, cy, radius)`         |
| `Line`     | `new(start, end)`             |
| `Polyline` | `new(points)`, `.closed(bool)` |
| `Rect`     | `new(x, y, width, height)`    |

Every shape also has an `into_styled` method, a chainable alternative to `Styled::new`:

```rust
use qwarks_draw::{Canvas, Circle, Draw};

fn dot(canvas: &Canvas) {
    Circle::new(50.0, 50.0, 5.0)
        .into_styled()
        .fill("red")
        .draw(canvas);
}
```

To draw something made of several styled shapes, implement `Draw` for your type.

The set of shapes is fixed: the trait that traces them is internal to the crate.
