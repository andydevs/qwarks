# qwarks

Quick Webassembly Animation Rigidbody Kinematics Simulator: a Rust workspace
for drawing and animating on an HTML canvas through WebAssembly, with a demo
site that animates a solar system.

- `crates/qwarks_draw` — canvas drawing library ([README](crates/qwarks_draw/README.md))
- `crates/qwarks_loop` — `requestAnimationFrame` loop ([README](crates/qwarks_loop/README.md))
- `www/` — wasm-bindgen crate (`qwarks-www`) plus a Vite site that loads it

## Installation

Requires Rust with the `wasm32-unknown-unknown` target,
[wasm-pack](https://rustwasm.github.io/wasm-pack/), and Node.js.

```sh
rustup target add wasm32-unknown-unknown
git clone https://github.com/andydevs/qwarks
cd qwarks/www
npm install
```

## Usage

Run the demo site from `www/`:

```sh
npm start       # build wasm (dev) and start the Vite dev server;
                # Rust changes rebuild the wasm and reload the page
npm run build   # build wasm (release) and bundle into www/dist
npm run preview # serve the built site
```

To use the libraries in your own project, depend on them via git:

```toml
[dependencies]
qwarks_draw = { git = "https://github.com/andydevs/qwarks" }
qwarks_loop = { git = "https://github.com/andydevs/qwarks" }
wasm-bindgen = "0.2"
```

A minimal animation, drawing on `<canvas id="scene">`:

```rust,no_run
use qwarks_draw::{Canvas, Circle, Draw};
use qwarks_loop::{FrameCtx, RAFLoop};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
fn start() {
    let canvas = Canvas::from_selector("#scene").expect("Can't make canvas");
    let rl = RAFLoop::new(move |ctx: FrameCtx| {
        let x = 150.0 + 100.0 * ctx.timestamp.to_seconds().sin();
        canvas.clear();
        Circle::new(x, 75.0, 10.0).fill(true).draw(&canvas);
    })
    .expect("Failed to start animation loop");

    // The loop stops when dropped, so leak it to run for the life of the page
    Box::leak(Box::new(rl));
}
```

Run the workspace tests with `cargo test`.
