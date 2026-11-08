//! Phase times: a stopwatch that records how long each named step of a picture took, for the client's timing log.

use std::time::{Duration, Instant};

/// How long one named step took.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lap {
	pub name: &'static str,
	pub duration: Duration,
}

/// Runs from its start and records a [`Lap`] each time a step ends.
#[derive(Debug)]
pub struct Stopwatch {
	last_lap_ended: Instant,
	laps: Vec<Lap>,
}

impl Stopwatch {
	pub fn start() -> Stopwatch {
		Stopwatch {
			last_lap_ended: Instant::now(),
			laps: Vec::new(),
		}
	}

	/// Ends the step that began when the previous one ended and names it.
	pub fn lap(
		&mut self,
		name: &'static str,
	) {
		let now = Instant::now();
		self.laps.push(Lap {
			name,
			duration: now.duration_since(self.last_lap_ended),
		});
		self.last_lap_ended = now;
	}

	/// Adds the laps of a step that was measured elsewhere and took place since the previous lap ended: they stand for that time.
	pub fn absorb(
		&mut self,
		laps: Vec<Lap>,
	) {
		self.laps.extend(laps);
		self.last_lap_ended = Instant::now();
	}

	/// Adds a lap measured elsewhere that took place inside the steps already recorded (a time on another clock, such as the GPU's).
	pub fn absorb_lap(
		&mut self,
		lap: Lap,
	) {
		self.laps.push(lap);
	}

	pub fn into_laps(self) -> Vec<Lap> {
		self.laps
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn laps_come_back_in_the_order_they_ended() {
		let mut watch = Stopwatch::start();
		watch.lap("first");
		watch.lap("second");
		let names: Vec<&str> = watch.into_laps().iter().map(|lap| lap.name).collect();
		assert_eq!(names, ["first", "second"]);
	}
}
