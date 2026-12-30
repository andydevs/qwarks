use std::fmt::Display;
use std::ops::{Add, Div, Mul, Sub};

const BASE_UNITS: &str = "ms";

const CONV_MILLIS: f64 = 1.0;

const CONV_SECONDS: f64 = 1000.0;

#[derive(Debug, Clone, Copy)]
pub struct Time(f64);

impl Time {
    pub const SECONDS: Time = Time::from_seconds(1.0);

    pub const MILLIS: Time = Time::from_millis(1.0);

    pub const ZERO: Time = Time(0.0);

    pub const fn from_seconds(secs: f64) -> Self {
        Self(secs * CONV_SECONDS)
    }

    pub const fn from_millis(millis: f64) -> Self {
        Self(millis * CONV_MILLIS)
    }

    pub const fn to_seconds(&self) -> f64 {
        self.0 / CONV_SECONDS
    }

    pub const fn to_millis(&self) -> f64 {
        self.0 / CONV_MILLIS
    }
}

impl Display for Time {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.0, BASE_UNITS)
    }
}

impl Add for Time {
    type Output = Time;

    fn add(self, rhs: Self) -> Self::Output {
        Time(self.0 + rhs.0)
    }
}

impl Add<&Time> for Time {
    type Output = Time;

    fn add(self, rhs: &Time) -> Self::Output {
        Time(self.0 + rhs.0)
    }
}

impl Sub for Time {
    type Output = Time;

    fn sub(self, rhs: Self) -> Self::Output {
        Time(self.0 - rhs.0)
    }
}

impl Sub<&Time> for Time {
    type Output = Time;

    fn sub(self, rhs: &Time) -> Self::Output {
        Time(self.0 - rhs.0)
    }
}

impl Mul<f64> for Time {
    type Output = Time;

    fn mul(self, rhs: f64) -> Self::Output {
        Time(self.0 * rhs)
    }
}

impl Mul<Time> for f64 {
    type Output = Time;

    fn mul(self, rhs: Time) -> Self::Output {
        Time(self * rhs.0)
    }
}

impl Div<f64> for Time {
    type Output = Time;

    fn div(self, rhs: f64) -> Self::Output {
        Time(self.0 / rhs)
    }
}

impl Div for Time {
    type Output = f64;

    fn div(self, rhs: Self) -> Self::Output {
        self.0 / rhs.0
    }
}
