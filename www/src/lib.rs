//! WebAssembly entry point for the qwarks demo site.
//!
//! Animates a solar system of circular bodies on the `#solar-system` canvas.

mod console;
mod solar_system;

use qwarks_draw::{Canvas, Draw};
use qwarks_loop::{FrameCtx, RAFLoop};
use solar_system::BodySystem;
use wasm_bindgen::prelude::*;

/// Starts the solar system animation. Runs when the module is initialized.
///
/// # Side Effects
/// Installs the panic hook, then starts a frame loop that clears and redraws the canvas on
/// every frame. The loop is leaked so it runs for the life of the page.
///
/// # Panics
/// Panics if the `#solar-system` canvas cannot be bound or the loop cannot be started.
#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();
    log!("Anim loaded");

    // Get canvas('s)
    let solar_system_canvas = Canvas::from_selector("#solar-system").expect("Can't make canvas");

    // Create loop
    let rl = RAFLoop::new(move |ctx: FrameCtx| {
        // Get timestamp and canvas center
        let t = ctx.timestamp / 1000.0;

        // Draw Solar system
        let (width, height) = solar_system_canvas.dimensions();
        let x0 = f64::from(width) / 2.0;
        let y0 = f64::from(height) / 2.0;
        solar_system_canvas.clear();
        BodySystem::new(t, x0, y0).draw(&solar_system_canvas);
    })
    .expect("Failed to create loop");

    // Leak
    Box::leak::<'static>(Box::new(rl));
}
