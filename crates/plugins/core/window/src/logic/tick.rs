//! The client's update clock: a fixed number of updates per second, whatever the display's frame rate.
//!
//! The simulation of a client and of a solo game steps 60 times per second (docs/design/time-and-determinism.md,
//! "Decision: a tick rate per mode"). On a 60 Hz display that is one update per rendered frame, as in the original;
//! on a faster display some frames have no update and the picture is blended between updates, on a slower one a frame
//! runs more than one. Time is counted in whole nanoseconds, so nothing drifts.

use std::time::Duration;

use pz_core::time::{CLIENT_TICK_RATE, TickRate};

const NANOS_PER_SECOND: u128 = 1_000_000_000;
/// The most updates one frame may run. Longer stalls lose the time beyond it rather than run a burst of updates to
/// catch up (the original does not catch up either; time-and-determinism "Stalls").
pub const MAX_TICKS_PER_FRAME: u32 = 5;

/// What one rendered frame has to do about the simulation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameTicks {
	/// How many updates to run before drawing this frame.
	pub ticks: u32,
	/// How far the picture is between the last update and the next one, 0 up to (not including) 1.
	pub blend: f64,
	/// Time lost to a stall, not run later.
	pub dropped: Duration,
	/// The real time this frame owes: the time since the previous frame less what a stall lost. Free movement that is not part of the
	/// simulation (the free camera's pan) advances by this, so it moves a little every frame instead of in whole updates.
	pub elapsed: Duration,
}

/// Turns the real time between frames into a number of updates.
#[derive(Debug, Clone)]
pub struct TickDriver {
	rate: TickRate,
	/// Elapsed time not yet turned into updates, in units of nanosecond-ticks (nanoseconds times the rate), so that
	/// a whole update is `NANOS_PER_SECOND` units of it.
	carried_units: u128,
	total_ticks: u64,
}

impl TickDriver {
	/// A driver for a world that steps `rate` times per second.
	pub fn new(rate: TickRate) -> TickDriver {
		TickDriver {
			rate,
			carried_units: 0,
			total_ticks: 0,
		}
	}

	/// A driver at the rate of a client and of a solo game, 60 updates per second.
	pub fn for_client() -> TickDriver {
		TickDriver::new(CLIENT_TICK_RATE)
	}

	/// The updates run so far.
	pub fn total_ticks(&self) -> u64 {
		self.total_ticks
	}

	/// Adds the time since the previous frame and says how many updates this frame runs.
	pub fn advance(
		&mut self,
		elapsed: Duration,
	) -> FrameTicks {
		let rate = u128::from(self.rate.per_second());
		self.carried_units += elapsed.as_nanos() * rate;
		let due = self.carried_units / NANOS_PER_SECOND;
		let ticks = due.min(u128::from(MAX_TICKS_PER_FRAME));
		let dropped_units = (due - ticks) * NANOS_PER_SECOND;
		self.carried_units -= ticks * NANOS_PER_SECOND + dropped_units;
		self.total_ticks += ticks as u64;
		let dropped = Duration::from_nanos((dropped_units / rate) as u64);
		FrameTicks {
			ticks: ticks as u32,
			blend: self.carried_units as f64 / NANOS_PER_SECOND as f64,
			dropped,
			elapsed: elapsed.saturating_sub(dropped),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn frame(nanos: u64) -> Duration {
		Duration::from_nanos(nanos)
	}

	#[test]
	fn the_client_driver_runs_at_sixty_updates_per_second() {
		let mut driver = TickDriver::for_client();
		assert_eq!(driver.advance(Duration::from_secs(1)).ticks, MAX_TICKS_PER_FRAME);
		let mut driver = TickDriver::for_client();
		let ticks: u32 = (0..60).map(|_| driver.advance(frame(16_666_667)).ticks).sum();
		assert_eq!(ticks, 60);
	}

	#[test]
	fn a_frame_of_one_sixtieth_of_a_second_runs_one_update() {
		let mut driver = TickDriver::new(CLIENT_TICK_RATE);
		for _ in 0..10 {
			// 1 / 60 s is 16 666 666.67 ns: three frames of 16 666 667, 16 666 667, 16 666 666 make 50 ms.
			assert_eq!(driver.advance(frame(16_666_667)).ticks, 1);
		}
		assert_eq!(driver.total_ticks(), 10);
	}

	#[test]
	fn a_fast_display_runs_sixty_updates_in_a_second_and_blends_between_them() {
		let mut driver = TickDriver::new(CLIENT_TICK_RATE);
		let mut frames_without_update = 0;
		let mut longest_blend = 0.0f64;
		// 144 frames of 1/144 s; each frame's length is the difference of two rounded times, so they add up to
		// exactly one second.
		let mut spent = 0u64;
		for index in 0..144u64 {
			let target = (index + 1) * 1_000_000_000 / 144;
			let result = driver.advance(frame(target - spent));
			spent = target;
			if result.ticks == 0 {
				frames_without_update += 1;
			}
			longest_blend = longest_blend.max(result.blend);
		}
		assert_eq!(driver.total_ticks(), 60);
		assert!(frames_without_update > 70);
		assert!((0.0..1.0).contains(&longest_blend));
	}

	#[test]
	fn a_slow_display_runs_several_updates_per_frame() {
		let mut driver = TickDriver::new(CLIENT_TICK_RATE);
		let result = driver.advance(frame(33_333_334));
		assert_eq!(result.ticks, 2);
		assert_eq!(result.dropped, Duration::ZERO);
	}

	#[test]
	fn a_stall_loses_its_time_instead_of_running_a_burst() {
		let mut driver = TickDriver::new(CLIENT_TICK_RATE);
		let result = driver.advance(Duration::from_secs(2));
		assert_eq!(result.ticks, MAX_TICKS_PER_FRAME);
		// 2 s is 120 updates; 5 ran; 115 updates of 1/60 s were dropped.
		let expected = Duration::from_secs_f64(115.0 / 60.0);
		assert!(result.dropped.abs_diff(expected) <= Duration::from_nanos(1));
		assert_eq!(driver.advance(frame(0)).ticks, 0);
	}

	#[test]
	fn a_frame_owes_its_real_time_less_what_a_stall_lost() {
		let mut driver = TickDriver::new(CLIENT_TICK_RATE);
		assert_eq!(driver.advance(frame(6_944_444)).elapsed, frame(6_944_444));
		let stalled = driver.advance(Duration::from_secs(2));
		assert_eq!(stalled.elapsed + stalled.dropped, Duration::from_secs(2));
		assert!(stalled.elapsed < Duration::from_millis(100));
	}

	#[test]
	fn no_time_passing_runs_no_update_and_keeps_the_blend() {
		let mut driver = TickDriver::new(CLIENT_TICK_RATE);
		driver.advance(frame(8_333_333));
		let result = driver.advance(Duration::ZERO);
		assert_eq!(result.ticks, 0);
		assert!((result.blend - 0.5).abs() < 1e-6);
	}
}
