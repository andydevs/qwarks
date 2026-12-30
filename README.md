# qwarks

Quick Webassembly Animation Rigidbody Kinematics Simulator: a Rust workspace for drawing and
animating on an HTML canvas from WebAssembly.

- [`qwarks_draw`](crates/qwarks_draw/README.md): canvas drawing library
- [`qwarks_loop`](crates/qwarks_loop/README.md): `requestAnimationFrame` loop
- `www/`: demo site built on both

## Installation

Requires Rust with the `wasm32-unknown-unknown` target,
[wasm-pack](https://rustwasm.github.io/wasm-pack/), and Node.js.

```sh
rustup target add wasm32-unknown-unknown
git clone https://github.com/andydevs/qwarks
cd qwarks/www
npm install
```

To use the libraries in another project, see the crate READMEs linked above.

## Usage

Run the demo site from `www/`:

```sh
npm start         # dev build and Vite dev server; Rust changes rebuild and reload the page
npm run build     # release build, bundled into www/dist
npm run preview   # serve the built bundle
```

Run the Rust tests from the repository root:

```sh
cargo test
```

Pushing to `main` deploys the demo site to GitHub Pages.
