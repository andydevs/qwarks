//! The [`Time`] type: a unit-aware time value and its arithmetic.

use std::fmt::Display;
use std::ops::{Add, Div, Mul, Sub};

/// Unit suffix used when displaying a [`Time`].
const BASE_UNITS: &str = "ms";

/// Base units (milliseconds) per millisecond.
const CONV_MILLIS: f64 = 1.0;

/// Base units (milliseconds) per second.
const CONV_SECONDS: f64 = 1000.0;

/// A span of time, or a timestamp measured from a time origin.
///
/// Stored internally as milliseconds. Use the constructors and `to_*` methods to
/// convert to and from a specific unit.
#[derive(Debug, Clone, Copy)]
pub struct Time(f64);

impl Time {
    /// No time at all.
    pub const ZERO: Time = Time(0.0);

    /// Creates a [`Time`] from a number of seconds.
    ///
    /// # Parameters
    /// - `secs`: the duration in seconds.
    ///
    /// # Returns
    /// The equivalent [`Time`].
    pub const fn from_seconds(secs: f64) -> Self {
        Self(secs * CONV_SECONDS)
    }

    /// Creates a [`Time`] from a number of milliseconds.
    ///
    /// # Parameters
    /// - `millis`: the duration in milliseconds.
    ///
    /// # Returns
    /// The equivalent [`Time`].
    pub const fn from_millis(millis: f64) -> Self {
        Self(millis * CONV_MILLIS)
    }

    /// Converts to seconds.
    ///
    /// # Returns
    /// This time as a number of seconds.
    pub const fn to_seconds(&self) -> f64 {
        self.0 / CONV_SECONDS
    }

    /// Converts to milliseconds.
    ///
    /// # Returns
    /// This time as a number of milliseconds.
    pub const fn to_millis(&self) -> f64 {
        self.0 / CONV_MILLIS
    }
}

/// Writes the value in milliseconds followed by `ms`. Width and precision flags are ignored.
impl Display for Time {
    /// Writes the value in milliseconds followed by `ms`. Width and precision flags are ignored.
    ///
    /// # Parameters
    /// - `f`: the formatter to write into.
    ///
    /// # Returns
    /// `Ok(())`, or the formatter's error.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.0, BASE_UNITS)
    }
}

/// Adds two times.
impl Add for Time {
    type Output = Time;

    /// Adds two times.
    ///
    /// # Parameters
    /// - `rhs`: the time to add.
    ///
    /// # Returns
    /// The sum.
    fn add(self, rhs: Self) -> Self::Output {
        Time(self.0 + rhs.0)
    }
}

/// Adds a borrowed time.
impl Add<&Time> for Time {
    type Output = Time;

    /// Adds a borrowed time.
    ///
    /// # Parameters
    /// - `rhs`: the time to add.
    ///
    /// # Returns
    /// The sum.
    fn add(self, rhs: &Time) -> Self::Output {
        Time(self.0 + rhs.0)
    }
}

/// Subtracts one time from another.
impl Sub for Time {
    type Output = Time;

    /// Subtracts one time from another.
    ///
    /// # Parameters
    /// - `rhs`: the time to subtract.
    ///
    /// # Returns
    /// The difference, which may be negative.
    fn sub(self, rhs: Self) -> Self::Output {
        Time(self.0 - rhs.0)
    }
}

/// Subtracts a borrowed time.
impl Sub<&Time> for Time {
    type Output = Time;

    /// Subtracts a borrowed time.
    ///
    /// # Parameters
    /// - `rhs`: the time to subtract.
    ///
    /// # Returns
    /// The difference, which may be negative.
    fn sub(self, rhs: &Time) -> Self::Output {
        Time(self.0 - rhs.0)
    }
}

/// Scales a time by a number.
impl Mul<f64> for Time {
    type Output = Time;

    /// Scales a time by a number.
    ///
    /// # Parameters
    /// - `rhs`: the scale factor.
    ///
    /// # Returns
    /// The scaled time.
    fn mul(self, rhs: f64) -> Self::Output {
        Time(self.0 * rhs)
    }
}

/// Scales a time by a number, with the number on the left.
impl Mul<Time> for f64 {
    type Output = Time;

    /// Scales a time by a number, with the number on the left.
    ///
    /// # Parameters
    /// - `rhs`: the time to scale.
    ///
    /// # Returns
    /// The scaled time.
    fn mul(self, rhs: Time) -> Self::Output {
        Time(self * rhs.0)
    }
}

/// Divides a time by a number.
impl Div<f64> for Time {
    type Output = Time;

    /// Divides a time by a number.
    ///
    /// # Parameters
    /// - `rhs`: the divisor.
    ///
    /// # Returns
    /// The divided time.
    fn div(self, rhs: f64) -> Self::Output {
        Time(self.0 / rhs)
    }
}

/// Computes the ratio of two times.
impl Div for Time {
    type Output = f64;

    /// Computes the ratio of two times.
    ///
    /// # Parameters
    /// - `rhs`: the time to divide by.
    ///
    /// # Returns
    /// The unitless ratio.
    fn div(self, rhs: Self) -> Self::Output {
        self.0 / rhs.0
    }
}
