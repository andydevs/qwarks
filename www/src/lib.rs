//! WebAssembly entry point for the qwarks demo site.
//!
//! Animates a solar system of circular bodies on the `#solar-system` canvas.

mod console;
use qwarks_draw::{Canvas, Circle, Draw};
use qwarks_loop::{FrameCtx, RAFLoop};
use wasm_bindgen::prelude::*;

/// A circular orbit around a parent body.
struct Orbit {
    /// Angular velocity, in radians per second.
    velocity: f64,
    /// Distance from the parent's center, in canvas pixels.
    radius: f64,
}

impl Orbit {
    /// Computes where on the orbit a body is at a given time.
    ///
    /// # Parameters
    /// - `t`: time in seconds.
    ///
    /// # Returns
    /// The `(x, y)` offset from the parent's center, in canvas pixels.
    fn position(&self, t: f64) -> (f64, f64) {
        let (u, v) = (self.velocity * t).sin_cos();
        let x = u * self.radius;
        let y = v * self.radius;
        (x, y)
    }
}

/// The appearance of a body.
#[derive(Clone, Copy)]
struct BodyShape {
    /// Radius, in canvas pixels.
    radius: f64,
    /// Fill color, as a CSS color string.
    color: &'static str,
}

impl BodyShape {
    /// Places a body with this appearance.
    ///
    /// # Parameters
    /// - `x`: the center's x-coordinate.
    /// - `y`: the center's y-coordinate.
    ///
    /// # Returns
    /// A [`Body`] centered at `(x, y)`.
    fn into_body(self, x: f64, y: f64) -> Body {
        Body { x, y, shape: self }
    }
}

/// A body positioned on the canvas.
struct Body {
    /// The center's x-coordinate.
    x: f64,
    /// The center's y-coordinate.
    y: f64,
    /// Size and color.
    shape: BodyShape,
}

impl Body {
    /// Creates a body orbiting this one.
    ///
    /// # Parameters
    /// - `t`: time in seconds.
    /// - `orbit`: the new body's orbit around this body.
    /// - `shape`: the new body's appearance.
    ///
    /// # Returns
    /// The new [`Body`], positioned where it is at time `t`.
    fn orbiting(&self, t: f64, orbit: Orbit, shape: BodyShape) -> Self {
        let (u, v) = orbit.position(t);
        Self { x: self.x + u, y: self.y + v, shape }
    }
}

impl Draw for Body {
    /// Draws the body as a circle filled with its color, with the default black stroke.
    ///
    /// # Parameters
    /// - `canvas`: the [`Canvas`] to draw onto.
    ///
    /// # Side Effects
    /// Paints onto `canvas`.
    ///
    /// # Panics
    /// Panics if the body's radius is negative.
    fn draw(&self, canvas: &Canvas) {
        Circle::new(self.x, self.y, self.shape.radius)
            .into_styled()
            .fill(self.shape.color)
            .draw(canvas);
    }
}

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

    // Create loop
    let my_canvas = Canvas::from_selector("#solar-system").expect("Can't make canvas");

    let rl = RAFLoop::new(move |ctx: FrameCtx| {
        let t = ctx.timestamp / 1000.0;
        let (width, height) = my_canvas.dimensions();
        let x0 = f64::from(width) / 2.0;
        let y0 = f64::from(height) / 2.0;
        my_canvas.clear();

        // Solar System
        let sun = BodyShape { radius: 20.0, color: "#fbb800" }.into_body(x0, y0);
        let red_planet = sun.orbiting(
            t,
            Orbit { radius: 60.0, velocity: 4.0 },
            BodyShape { radius: 4.0, color: "#ff3c00" },
        );
        let blue_planet = sun.orbiting(
            t,
            Orbit { radius: 120.0, velocity: 3.0 },
            BodyShape { radius: 8.0, color: "#00aaff" },
        );
        let inner_moon = blue_planet.orbiting(
            t,
            Orbit { radius: 20.0, velocity: 8.0 },
            BodyShape { radius: 2.0, color: "#bbbbbb" },
        );
        let gas_giant = sun.orbiting(
            t,
            Orbit { radius: 200.0, velocity: 1.0 },
            BodyShape { radius: 10.0, color: "#ccbb99" },
        );
        let gg_moon_1 = gas_giant.orbiting(
            t,
            Orbit { radius: 17.0, velocity: 8.0 },
            BodyShape { radius: 2.0, color: "#c4ac9f" },
        );
        let gg_moon_2 = gas_giant.orbiting(
            t,
            Orbit { radius: 25.0, velocity: 6.0 },
            BodyShape { radius: 2.0, color: "#8a817c" },
        );
        let gg_moon_3 = gas_giant.orbiting(
            t,
            Orbit { radius: 35.0, velocity: 3.0 },
            BodyShape { radius: 2.0, color: "#bbbbbb" },
        );
        let ice_giant = sun.orbiting(
            t,
            Orbit { radius: 300.0, velocity: 0.5 },
            BodyShape { radius: 8.0, color: "#4400aa" },
        );
        let ig_moon_1 = ice_giant.orbiting(
            t,
            Orbit { radius: 15.0, velocity: 1.5 },
            BodyShape { radius: 2.0, color: "#aabbcc" },
        );

        // Draw system
        sun.draw(&my_canvas);
        red_planet.draw(&my_canvas);
        blue_planet.draw(&my_canvas);
        inner_moon.draw(&my_canvas);
        gas_giant.draw(&my_canvas);
        gg_moon_1.draw(&my_canvas);
        gg_moon_2.draw(&my_canvas);
        gg_moon_3.draw(&my_canvas);
        ice_giant.draw(&my_canvas);
        ig_moon_1.draw(&my_canvas);
    })
    .expect("Failed to create loop");

    // Leak
    Box::leak::<'static>(Box::new(rl));
}
