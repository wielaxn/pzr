//! Partial Rust port of the author's own engine (C++).
//!
//! Time (time-and-determinism.md, "Delta time and configurable tick rates"). Of the three clocks the wall clock
//! belongs to the run loop (the driver is given the real time that passed, and no system reads it), simulation
//! time is the tick index and `dt` of the fixed tick, and game time is simulation time times a scale. `Time` holds
//! the last two. Three helpers convert a rule written for the original's tick rate into the current `dt`.

/// Ticks per second until the app is told otherwise: the client's rate.
pub const DEFAULT_TICK_RATE: f64 = 60.0;

/// A count of ticks is rounded up only past this much slack, so 0.3 s at 0.1 s is 3 ticks and not 4.
const COUNT_SLACK: f64 = 1e-9;

/// The simulation clock and the game clock, a resource every app has. During tick `n` it reads: `ticks() == n`
/// and `elapsed()` is the simulated time before the tick; it advances when the tick ends.
#[derive(Clone, Debug)]
pub struct Time {
	delta: f64,
	elapsed: f64,
	ticks: u64,
	game_seconds: f64,
	game_scale: f64,
}

impl Default for Time {
	fn default() -> Self {
		Self::new(DEFAULT_TICK_RATE)
	}
}

impl Time {
	pub fn new(tick_rate: f64) -> Self {
		Self {
			delta: 1.0 / tick_rate,
			elapsed: 0.0,
			ticks: 0,
			game_seconds: 0.0,
			game_scale: 1.0,
		}
	}

	/// Seconds of simulation time one tick covers.
	pub fn delta(&self) -> f64 {
		self.delta
	}

	/// Simulated seconds before this tick.
	pub fn elapsed(&self) -> f64 {
		self.elapsed
	}

	/// Ticks run before this one.
	pub fn ticks(&self) -> u64 {
		self.ticks
	}

	/// Ticks per second at the current `delta`.
	pub fn tick_rate(&self) -> f64 {
		1.0 / self.delta
	}

	/// Game seconds before this tick: simulation seconds times the scale in force when they passed.
	pub fn game_seconds(&self) -> f64 {
		self.game_seconds
	}

	pub fn game_scale(&self) -> f64 {
		self.game_scale
	}

	/// Game seconds per simulated second (a one-minute day is a scale, not a faster tick).
	pub fn set_game_scale(
		&mut self,
		scale: f64,
	) {
		self.game_scale = scale;
	}

	/// A change per reference tick, scaled to this tick: identical at the reference rate.
	pub fn scale_rate(
		&self,
		amount_per_reference_tick: f64,
		reference_delta: f64,
	) -> f64 {
		amount_per_reference_tick * (self.delta / reference_delta)
	}

	/// A chance rolled once per reference tick, as the chance for one tick of this length:
	/// `1 - (1 - p)^(dt / dt_ref)`.
	pub fn scale_hazard(
		&self,
		chance_per_reference_tick: f64,
		reference_delta: f64,
	) -> f64 {
		1.0 - (1.0 - chance_per_reference_tick).powf(self.delta / reference_delta)
	}

	/// A delay counted in reference ticks, as a whole number of ticks of this length (rounded up).
	pub fn scale_count(
		&self,
		reference_ticks: u64,
		reference_delta: f64,
	) -> u64 {
		let seconds = reference_ticks as f64 * reference_delta;
		((seconds / self.delta) - COUNT_SLACK).ceil().max(0.0) as u64
	}

	pub(crate) fn set_delta(
		&mut self,
		delta: f64,
	) {
		self.delta = delta;
	}

	pub(crate) fn advance(&mut self) {
		self.elapsed += self.delta;
		self.game_seconds += self.delta * self.game_scale;
		self.ticks += 1;
	}
}

/// How the run loop turns real time into ticks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stepping {
	/// Whole ticks of `1 / tick_rate` seconds from an accumulator of real time, at most `max_catch_up` per
	/// frame; real time beyond that is dropped, not caught up later.
	Fixed {
		tick_rate: f64,
		max_catch_up: u32,
	},
	/// One tick per frame whose `delta` is the real time of the frame, at most `max_delta`.
	Variable {
		max_delta: f64,
	},
}

/// What one frame of the run loop did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
	pub ticks_run: u32,
	/// How far into the next tick the leftover real time reaches (0 to 1): what the renderer interpolates by.
	pub alpha: f64,
	/// Real seconds dropped because the frame would have needed more than `max_catch_up` ticks.
	pub dropped_seconds: f64,
}

/// The accumulator of the fixed-step driver.
#[derive(Debug)]
pub(crate) struct StepDriver {
	pub(crate) stepping: Stepping,
	accumulator: f64,
}

/// What the driver decided for one frame: how many ticks to run, each of `delta` seconds.
pub(crate) struct FramePlan {
	pub(crate) ticks: u32,
	pub(crate) delta: f64,
	pub(crate) alpha: f64,
	pub(crate) dropped_seconds: f64,
}

/// A frame needs this much slack before it counts as a whole further tick, against rounding of the sum.
const TICK_SLACK: f64 = 1e-9;

impl StepDriver {
	pub(crate) fn new(stepping: Stepping) -> Self {
		Self {
			stepping,
			accumulator: 0.0,
		}
	}

	pub(crate) fn plan_frame(
		&mut self,
		real_seconds: f64,
	) -> FramePlan {
		match self.stepping {
			Stepping::Fixed {
				tick_rate,
				max_catch_up,
			} => self.plan_fixed(real_seconds, tick_rate, max_catch_up),
			Stepping::Variable {
				max_delta,
			} => FramePlan {
				ticks: 1,
				delta: real_seconds.min(max_delta),
				alpha: 0.0,
				dropped_seconds: (real_seconds - max_delta).max(0.0),
			},
		}
	}

	fn plan_fixed(
		&mut self,
		real_seconds: f64,
		tick_rate: f64,
		max_catch_up: u32,
	) -> FramePlan {
		let delta = 1.0 / tick_rate;
		self.accumulator += real_seconds;
		let due = ((self.accumulator / delta) + TICK_SLACK).floor() as u64;
		let ticks = due.min(u64::from(max_catch_up)) as u32;
		let dropped_ticks = due - u64::from(ticks);
		self.accumulator = (self.accumulator - due as f64 * delta).max(0.0);
		FramePlan {
			ticks,
			delta,
			alpha: (self.accumulator / delta).clamp(0.0, 1.0),
			dropped_seconds: dropped_ticks as f64 * delta,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_fixed_driver_runs_whole_ticks_and_keeps_the_remainder() {
		let mut driver = StepDriver::new(Stepping::Fixed {
			tick_rate: 10.0,
			max_catch_up: 4,
		});
		let first = driver.plan_frame(0.25);
		assert_eq!((first.ticks, first.dropped_seconds), (2, 0.0));
		assert!((first.alpha - 0.5).abs() < 1e-9);
		let second = driver.plan_frame(0.05);
		assert_eq!(second.ticks, 1);
		assert!(second.alpha.abs() < 1e-9);
	}

	#[test]
	fn the_fixed_driver_caps_catch_up_and_drops_the_rest() {
		let mut driver = StepDriver::new(Stepping::Fixed {
			tick_rate: 10.0,
			max_catch_up: 3,
		});
		let plan = driver.plan_frame(1.0);
		assert_eq!(plan.ticks, 3);
		assert!((plan.dropped_seconds - 0.7).abs() < 1e-9);
		assert_eq!(driver.plan_frame(0.0).ticks, 0);
	}

	#[test]
	fn the_variable_driver_runs_one_tick_of_the_frame_time_up_to_the_cap() {
		let mut driver = StepDriver::new(Stepping::Variable {
			max_delta: 0.05,
		});
		assert_eq!(driver.plan_frame(0.02).delta, 0.02);
		assert_eq!(driver.plan_frame(0.2).delta, 0.05);
	}

	#[test]
	fn rate_helpers_are_identical_at_the_reference_rate_and_convert_otherwise() {
		let reference = 0.1;
		let same = Time::new(10.0);
		assert_eq!(same.scale_rate(3.0, reference), 3.0);
		assert!((same.scale_hazard(0.2, reference) - 0.2).abs() < 1e-12);
		assert_eq!(same.scale_count(3, reference), 3);
		let fast = Time::new(40.0);
		assert!((fast.scale_rate(4.0, reference) - 1.0).abs() < 1e-12);
		// four quarter-length rolls give the same chance as one reference roll
		let per_tick = fast.scale_hazard(0.2, reference);
		assert!(((1.0 - per_tick).powi(4) - 0.8).abs() < 1e-12);
		assert_eq!(fast.scale_count(3, reference), 12);
		assert_eq!(Time::new(7.0).scale_count(1, reference), 1);
	}
}
