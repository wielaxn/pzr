//! How an aiming player that has no strafe clips to move it picks up speed and loses it (spec player-aiming AIM-S8).
//!
//! With the animation plugin the clips' own blend gives the player its start and stop. This is the same shape for an app without it: the
//! share of the steady strafe speed at each update since the keys went down or came up, from the stock's recorded steps (the motion
//! oracle's `aim-a` and `aim-b`, the same curve in all 16 runs with the pointer 400 pixels up). The recorded steps are whole 1/1024 tiles
//! on each axis, which is why the shares are twelfths.

/// (updates since the keys went down, share of the steady speed). Nothing moves for the first three updates (the key reaches the game
/// about three updates after the press), and the steady speed is there at update 10.
const START: [(f64, f64); 9] = [
	(0.0, 0.0),
	(2.0, 0.0),
	(3.0, 1.0 / 12.0),
	(4.0, 1.0 / 12.0),
	(5.0, 2.0 / 12.0),
	(6.0, 3.0 / 12.0),
	(7.0, 4.0 / 12.0),
	(8.0, 10.0 / 12.0),
	(10.0, 1.0),
];

/// (updates since the keys came up, share of the steady speed). The speed holds for three updates and is gone eight updates later.
const STOP: [(f64, f64); 12] = [
	(0.0, 1.0),
	(2.0, 1.0),
	(3.0, 11.0 / 12.0),
	(4.0, 10.0 / 12.0),
	(5.0, 8.0 / 12.0),
	(6.0, 6.0 / 12.0),
	(7.0, 4.0 / 12.0),
	(8.0, 3.0 / 12.0),
	(9.0, 2.0 / 12.0),
	(10.0, 1.0 / 12.0),
	(11.0, 0.0),
	(12.0, 0.0),
];

/// Updates a second the curves are counted in, so the ramp does not depend on the update rate.
const UPDATES_PER_SECOND: f64 = 60.0;

/// The share of the steady speed `updates` along `curve`; the last share beyond the end.
fn share_at(
	curve: &[(f64, f64)],
	updates: f64,
) -> f64 {
	for pair in curve.windows(2) {
		if updates <= pair[1].0 {
			let along = (updates - pair[0].0) / (pair[1].0 - pair[0].0);
			return pair[0].1 + along * (pair[1].1 - pair[0].1);
		}
	}
	curve[curve.len() - 1].1
}

/// The first update at which `curve` has `share`: where a player that already has that share joins it. A curve is level or all in one
/// direction, so the first segment that holds the share is the one.
fn first_update_with(
	curve: &[(f64, f64)],
	share: f64,
) -> f64 {
	for pair in curve.windows(2) {
		let (from, to) = (pair[0].1, pair[1].1);
		let between = share >= from.min(to) && share <= from.max(to);
		if between && from != to {
			return pair[0].0 + (share - from) / (to - from) * (pair[1].0 - pair[0].0);
		}
		if between && share == from {
			return pair[0].0;
		}
	}
	curve[curve.len() - 1].0
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Phase {
	#[default]
	Still,
	Rising,
	Falling,
}

/// The speed of an aiming player without the clips, between ticks.
// pzr:dev D111 an aiming player without the strafe clips starts and stops by these fitted shares, where the stock's come from the clips' blend
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StrafeRamp {
	phase: Phase,
	/// Updates along the curve of the phase.
	updates: f64,
	share: f64,
	/// The steady speed of the keys held last, which a stopping player keeps losing from.
	steady: f64,
	/// The direction of the keys held last (east and south, length 1): a stopping player goes on along it.
	heading: (f64, f64),
}

/// The keys that are down: the direction they give and the steady speed of the strafe in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeldKeys {
	pub direction: (f64, f64),
	pub steady: f64,
}

impl StrafeRamp {
	/// A ramp of a player that already moves at its steady speed: one that begins to aim while it walks.
	pub fn cruising() -> StrafeRamp {
		StrafeRamp {
			phase: Phase::Rising,
			updates: START[START.len() - 1].0,
			share: 1.0,
			steady: 0.0,
			heading: (0.0, 0.0),
		}
	}

	/// Whether the ramp has the player standing: it has not begun to rise, or it has fallen to nothing.
	pub fn is_still(&self) -> bool {
		self.phase == Phase::Still
	}

	/// Moves the clock on by `seconds`. `held` is the keys that are down, or `None` when none is.
	pub fn advance(
		&mut self,
		held: Option<HeldKeys>,
		seconds: f64,
	) {
		let updates = seconds * UPDATES_PER_SECOND;
		match (held, self.phase) {
			(Some(keys), phase) => {
				self.steady = keys.steady;
				self.heading = keys.direction;
				self.updates = match phase {
					Phase::Rising => self.updates + updates,
					_ => first_update_with(&START, self.share),
				};
				self.phase = Phase::Rising;
				self.share = share_at(&START, self.updates);
			}
			(None, Phase::Falling) => {
				self.updates += updates;
				self.share = share_at(&STOP, self.updates);
			}
			(None, Phase::Rising) => {
				self.phase = Phase::Falling;
				self.updates = first_update_with(&STOP, self.share);
				self.share = share_at(&STOP, self.updates);
			}
			(None, Phase::Still) => {}
		}
		if self.phase == Phase::Falling && self.share <= 0.0 {
			*self = StrafeRamp::default();
		}
	}

	/// The speed in squares a second after the last [`advance`](StrafeRamp::advance).
	pub fn speed(&self) -> f64 {
		self.share * self.steady
	}

	/// The direction the player moves in: the last keys' (east and south, length 1).
	pub fn heading(&self) -> (f64, f64) {
		self.heading
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const TICK: f64 = 1.0 / 60.0;

	fn east(steady: f64) -> Option<HeldKeys> {
		Some(HeldKeys {
			direction: (1.0, 0.0),
			steady,
		})
	}

	fn speeds(
		ramp: &mut StrafeRamp,
		held: Option<HeldKeys>,
		ticks: usize,
	) -> Vec<f64> {
		(0..ticks)
			.map(|_| {
				ramp.advance(held, TICK);
				ramp.speed()
			})
			.collect()
	}

	/// AIM-S8: nothing for three updates, then the recorded steps (0.083, 0.083, 0.166, 0.249, 0.331, 0.829, 0.911, 0.994 at 0.994 tiles a
	/// second), and the steady speed at update 10.
	#[test]
	fn the_start_follows_the_recorded_steps() {
		let mut ramp = StrafeRamp::default();
		let got = speeds(&mut ramp, east(0.9944), 11);
		let recorded =
			[0.0, 0.0, 0.0, 0.0829, 0.0829, 0.1657, 0.2486, 0.3314, 0.8287, 0.9115, 0.9943];
		for (tick, (got, recorded)) in got.iter().zip(recorded).enumerate() {
			assert!((got - recorded).abs() < 0.005, "update {tick}: {got} against {recorded}");
		}
	}

	/// AIM-S8: the speed holds three updates after the keys come up and is gone eight updates later (0.9115, 0.8286, 0.6629, 0.4972,
	/// 0.3314, 0.2486, 0.1657, 0.0829, 0).
	#[test]
	fn the_stop_follows_the_recorded_steps() {
		let mut ramp = StrafeRamp::default();
		speeds(&mut ramp, east(0.9944), 60);
		let got = speeds(&mut ramp, None, 12);
		let recorded = [
			0.9944, 0.9944, 0.9944, 0.9115, 0.8286, 0.6629, 0.4972, 0.3314, 0.2486, 0.1657, 0.0829,
			0.0,
		];
		for (tick, (got, recorded)) in got.iter().zip(recorded).enumerate() {
			assert!((got - recorded).abs() < 0.005, "update {tick}: {got} against {recorded}");
		}
		assert!(ramp.is_still());
	}

	/// The distance covered does not depend on the update rate.
	#[test]
	fn the_ramp_does_not_depend_on_the_update_rate() {
		let covered = |rate: f64| {
			let mut ramp = StrafeRamp::default();
			(0..(0.5 * rate) as usize)
				.map(|_| {
					ramp.advance(east(1.0), 1.0 / rate);
					ramp.speed() / rate
				})
				.sum::<f64>()
		};
		assert!((covered(30.0) - covered(60.0)).abs() < 0.02);
		assert!((covered(144.0) - covered(60.0)).abs() < 0.02);
	}

	/// Keys pressed again while the speed is falling take it up from where it is.
	#[test]
	fn a_press_while_stopping_rises_from_the_speed_reached() {
		let mut ramp = StrafeRamp::default();
		speeds(&mut ramp, east(1.0), 60);
		speeds(&mut ramp, None, 6);
		ramp.advance(None, TICK);
		let before = ramp.speed();
		ramp.advance(east(1.0), TICK);
		assert!(ramp.speed() > 0.5 * before, "{before} then {}", ramp.speed());
	}

	/// A player that walks and then aims keeps moving.
	#[test]
	fn a_cruising_ramp_is_at_its_steady_speed_at_once() {
		let mut ramp = StrafeRamp::cruising();
		ramp.advance(east(0.7), TICK);
		assert!((ramp.speed() - 0.7).abs() < 1e-9);
	}

	/// A player that lets go of its keys goes on in the direction it was going.
	#[test]
	fn a_stopping_player_keeps_its_heading() {
		let mut ramp = StrafeRamp::default();
		speeds(&mut ramp, east(1.0), 30);
		ramp.advance(None, TICK);
		assert_eq!(ramp.heading(), (1.0, 0.0));
	}
}
