//! Simulation time: fixed ticks, and the in-game clock.
//!
//! The simulation advances in fixed ticks ([time and determinism](../../../docs/design/time-and-determinism.md)).
//! Wall-clock time is never used by simulation code; durations given in seconds are converted to ticks here.

use std::fmt;

use crate::CoreError;

/// Simulation updates per wall-clock second. Measured on the stock dedicated server (42.22.0, idle,
/// `PauseEmpty=false`): 10.00 updates per second, run `20261103T074850Z-e18249`
/// (docs/design/time-and-determinism.md).
pub const TICKS_PER_SECOND: u32 = 10;

/// Hours in one in-game day.
pub const HOURS_PER_DAY: f64 = 24.0;

/// A count of simulation ticks since the world started. Tick 0 is the first update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Tick(pub u64);

impl Tick {
    /// The tick after this one.
    pub const fn next(self) -> Tick {
        Tick(self.0 + 1)
    }

    /// Ticks from `earlier` to this tick; zero when `earlier` is later.
    pub const fn ticks_since(self, earlier: Tick) -> u64 {
        self.0.saturating_sub(earlier.0)
    }

    /// Wall-clock seconds that this many ticks take at the fixed tick rate.
    pub fn as_seconds(self) -> f64 {
        self.0 as f64 / f64::from(TICKS_PER_SECOND)
    }

    /// The number of whole ticks closest to `seconds` at the fixed tick rate.
    pub fn from_seconds(seconds: f64) -> Result<Tick, CoreError> {
        if !seconds.is_finite() || seconds < 0.0 {
            return Err(CoreError::InvalidDuration(format!("{seconds} s")));
        }
        Ok(Tick((seconds * f64::from(TICKS_PER_SECOND)).round() as u64))
    }
}

impl fmt::Display for Tick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "tick {}", self.0)
    }
}

/// The in-game clock: hours of game time since the world's start time. How fast it runs against ticks is a
/// sandbox setting and belongs to the climate domain, not to this type.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct GameTime {
    hours: f64,
}

impl GameTime {
    /// The clock at `hours` since the world's start.
    pub fn from_hours(hours: f64) -> Result<GameTime, CoreError> {
        if !hours.is_finite() || hours < 0.0 {
            return Err(CoreError::InvalidDuration(format!("{hours} h")));
        }
        Ok(GameTime { hours })
    }

    /// Hours since the world's start.
    pub const fn hours(self) -> f64 {
        self.hours
    }

    /// The clock moved forward by `hours` of game time.
    pub fn advanced_by(self, hours: f64) -> Result<GameTime, CoreError> {
        if !hours.is_finite() || hours < 0.0 {
            return Err(CoreError::InvalidDuration(format!("{hours} h")));
        }
        Ok(GameTime {
            hours: self.hours + hours,
        })
    }

    /// Whole in-game days since the world's start.
    pub fn days_elapsed(self) -> u64 {
        (self.hours / HOURS_PER_DAY).floor() as u64
    }

    /// The hour within the current day, from 0 up to but not including 24.
    pub fn hour_of_day(self) -> f64 {
        self.hours.rem_euclid(HOURS_PER_DAY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_wall_second_is_ten_ticks() {
        assert_eq!(Tick::from_seconds(1.0).unwrap(), Tick(10));
        assert_eq!(Tick(600).as_seconds(), 60.0);
    }

    #[test]
    fn seconds_round_to_the_nearest_tick() {
        assert_eq!(Tick::from_seconds(0.26).unwrap(), Tick(3));
        assert_eq!(Tick::from_seconds(0.24).unwrap(), Tick(2));
    }

    #[test]
    fn negative_or_infinite_durations_are_rejected() {
        assert!(Tick::from_seconds(-1.0).is_err());
        assert!(Tick::from_seconds(f64::NAN).is_err());
        assert!(GameTime::from_hours(f64::INFINITY).is_err());
        assert!(GameTime::default().advanced_by(-0.5).is_err());
    }

    #[test]
    fn ticks_since_never_goes_negative() {
        assert_eq!(Tick(5).ticks_since(Tick(9)), 0);
        assert_eq!(Tick(9).ticks_since(Tick(5)), 4);
    }

    #[test]
    fn game_clock_wraps_hours_into_days() {
        let t = GameTime::from_hours(9.0)
            .unwrap()
            .advanced_by(40.5)
            .unwrap();
        assert_eq!(t.days_elapsed(), 2);
        assert_eq!(t.hour_of_day(), 1.5);
    }
}
