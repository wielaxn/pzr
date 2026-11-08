//! Simulation time: fixed ticks, and the in-game clock.
//!
//! The simulation advances in fixed ticks ([time and determinism](../../../docs/design/time-and-determinism.md)).
//! Wall-clock time is never used by simulation code; durations given in seconds are converted to ticks here.

use std::fmt;
use std::num::NonZeroU32;

use crate::CoreError;

/// Seconds in one in-game hour.
const SECONDS_PER_HOUR: f64 = 3600.0;

/// Game seconds that pass per wall-clock second at the default day length (90 real minutes per game day), in
/// every mode (docs/design/time-and-determinism.md, "Measured rates").
pub const DEFAULT_GAME_SECONDS_PER_WALL_SECOND: f64 = 16.0;

/// Ticks per wall-clock second of a dedicated server's world: 10, the measured rate of the stock server
/// (docs/design/time-and-determinism.md, "Decision: a tick rate per mode" and "Measured rates").
pub const SERVER_TICK_RATE: TickRate = TickRate::fixed(10);

/// Ticks per wall-clock second of a client's own simulation and of a solo game: 60, the stock client's default
/// frame rate (docs/design/time-and-determinism.md, "Decision: a tick rate per mode" and "Measured rates").
pub const CLIENT_TICK_RATE: TickRate = TickRate::fixed(60);

/// How many simulation ticks run per wall-clock second. Never zero. It is a parameter of a world, not a global:
/// the server and the client step at different rates (docs/design/time-and-determinism.md).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TickRate(NonZeroU32);

impl TickRate {
	/// A rate of `ticks_per_second`, which must not be zero.
	pub fn new(ticks_per_second: u32) -> Result<TickRate, CoreError> {
		NonZeroU32::new(ticks_per_second)
			.map(TickRate)
			.ok_or(CoreError::InvalidTickRate(ticks_per_second))
	}

	/// A rate known at compile time; panics (a compile error in a constant) when `ticks_per_second` is zero.
	const fn fixed(ticks_per_second: u32) -> TickRate {
		match NonZeroU32::new(ticks_per_second) {
			Some(rate) => TickRate(rate),
			None => panic!("a tick rate is never zero"),
		}
	}

	/// Ticks in one wall-clock second.
	pub const fn per_second(self) -> u32 {
		self.0.get()
	}

	/// Wall-clock seconds that one tick takes.
	pub fn seconds_per_tick(self) -> f64 {
		1.0 / f64::from(self.per_second())
	}

	/// Hours of game time that pass in one tick when the game clock runs `game_seconds_per_wall_second` game
	/// seconds per wall-clock second. The clock speed is per second, so a faster rate gives smaller steps.
	pub fn game_hours_per_tick(self, game_seconds_per_wall_second: f64) -> f64 {
		game_seconds_per_wall_second * self.seconds_per_tick() / SECONDS_PER_HOUR
	}
}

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

	/// Wall-clock seconds that this many ticks take at `rate`.
	pub fn as_seconds(self, rate: TickRate) -> f64 {
		self.0 as f64 / f64::from(rate.per_second())
	}

	/// The number of whole ticks closest to `seconds` at `rate`.
	pub fn from_seconds(seconds: f64, rate: TickRate) -> Result<Tick, CoreError> {
		if !seconds.is_finite() || seconds < 0.0 {
			return Err(CoreError::InvalidDuration(format!("{seconds} s")));
		}
		Ok(Tick((seconds * f64::from(rate.per_second())).round() as u64))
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

	/// The clock after one tick of a world that steps at `rate`, with the game clock at its default speed
	/// ([`DEFAULT_GAME_SECONDS_PER_WALL_SECOND`]). The step is smaller at a faster rate; a wall-clock second
	/// moves the clock by the same amount at any rate.
	pub fn after_tick(self, rate: TickRate) -> GameTime {
		GameTime {
			hours: self.hours + rate.game_hours_per_tick(DEFAULT_GAME_SECONDS_PER_WALL_SECOND),
		}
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
	fn one_wall_second_is_as_many_ticks_as_the_rate() {
		assert_eq!(Tick::from_seconds(1.0, SERVER_TICK_RATE).unwrap(), Tick(10));
		assert_eq!(Tick::from_seconds(1.0, CLIENT_TICK_RATE).unwrap(), Tick(60));
		assert_eq!(Tick(600).as_seconds(SERVER_TICK_RATE), 60.0);
		assert_eq!(Tick(600).as_seconds(CLIENT_TICK_RATE), 10.0);
	}

	#[test]
	fn seconds_round_to_the_nearest_tick() {
		assert_eq!(Tick::from_seconds(0.26, SERVER_TICK_RATE).unwrap(), Tick(3));
		assert_eq!(Tick::from_seconds(0.24, SERVER_TICK_RATE).unwrap(), Tick(2));
	}

	#[test]
	fn a_tick_rate_must_not_be_zero() {
		assert_eq!(TickRate::new(0), Err(CoreError::InvalidTickRate(0)));
		assert_eq!(TickRate::new(10), Ok(SERVER_TICK_RATE));
		assert_eq!(TickRate::new(60).unwrap().per_second(), 60);
	}

	#[test]
	fn game_time_per_wall_second_does_not_depend_on_the_rate() {
		for rate in [SERVER_TICK_RATE, CLIENT_TICK_RATE] {
			let per_tick = rate.game_hours_per_tick(DEFAULT_GAME_SECONDS_PER_WALL_SECOND);
			let per_second = per_tick * f64::from(rate.per_second());
			assert!((per_second * 3600.0 - 16.0).abs() < 1e-9);
		}
	}

	#[test]
	fn negative_or_infinite_durations_are_rejected() {
		assert!(Tick::from_seconds(-1.0, SERVER_TICK_RATE).is_err());
		assert!(Tick::from_seconds(f64::NAN, SERVER_TICK_RATE).is_err());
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
