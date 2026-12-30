//! The solar system: bodies, their orbits, and how they are drawn.

use qwarks_draw::{Canvas, Circle, Draw};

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

/// The solar system at one instant.
pub(crate) struct BodySystem {
    /// Time in seconds.
    t: f64,
    /// The sun's x-coordinate, in canvas pixels.
    x0: f64,
    /// The sun's y-coordinate, in canvas pixels.
    y0: f64,
}

impl BodySystem {
    /// Creates the system as it is at a given time.
    ///
    /// # Parameters
    /// - `t`: time in seconds.
    /// - `x0`: the sun's x-coordinate.
    /// - `y0`: the sun's y-coordinate.
    ///
    /// # Returns
    /// A [`BodySystem`] centered at `(x0, y0)`.
    pub(crate) fn new(t: f64, x0: f64, y0: f64) -> Self {
        Self { t, x0, y0 }
    }
}

impl Draw for BodySystem {
    /// Draws every body where it is at the system's time.
    ///
    /// # Parameters
    /// - `canvas`: the [`Canvas`] to draw onto.
    ///
    /// # Side Effects
    /// Paints onto `canvas`, without clearing it first.
    fn draw(&self, canvas: &Canvas) {
        // Solar System
        let sun = BodyShape { radius: 20.0, color: "#fbb800" }.into_body(self.x0, self.y0);
        let red_planet = sun.orbiting(
            self.t,
            Orbit { radius: 60.0, velocity: 4.0 },
            BodyShape { radius: 4.0, color: "#ff3c00" },
        );
        let blue_planet = sun.orbiting(
            self.t,
            Orbit { radius: 120.0, velocity: 3.0 },
            BodyShape { radius: 8.0, color: "#00aaff" },
        );
        let inner_moon = blue_planet.orbiting(
            self.t,
            Orbit { radius: 20.0, velocity: 8.0 },
            BodyShape { radius: 2.0, color: "#bbbbbb" },
        );
        let gas_giant = sun.orbiting(
            self.t,
            Orbit { radius: 200.0, velocity: 1.0 },
            BodyShape { radius: 10.0, color: "#ccbb99" },
        );
        let gg_moon_1 = gas_giant.orbiting(
            self.t,
            Orbit { radius: 17.0, velocity: 8.0 },
            BodyShape { radius: 2.0, color: "#c4ac9f" },
        );
        let gg_moon_2 = gas_giant.orbiting(
            self.t,
            Orbit { radius: 25.0, velocity: 6.0 },
            BodyShape { radius: 2.0, color: "#8a817c" },
        );
        let gg_moon_3 = gas_giant.orbiting(
            self.t,
            Orbit { radius: 35.0, velocity: 3.0 },
            BodyShape { radius: 2.0, color: "#bbbbbb" },
        );
        let ice_giant = sun.orbiting(
            self.t,
            Orbit { radius: 300.0, velocity: 0.5 },
            BodyShape { radius: 8.0, color: "#4400aa" },
        );
        let ig_moon_1 = ice_giant.orbiting(
            self.t,
            Orbit { radius: 15.0, velocity: 1.5 },
            BodyShape { radius: 2.0, color: "#aabbcc" },
        );

        // Draw system
        sun.draw(canvas);
        red_planet.draw(canvas);
        blue_planet.draw(canvas);
        inner_moon.draw(canvas);
        gas_giant.draw(canvas);
        gg_moon_1.draw(canvas);
        gg_moon_2.draw(canvas);
        gg_moon_3.draw(canvas);
        ice_giant.draw(canvas);
        ig_moon_1.draw(canvas);
    }
}
