//! The steady speed of a gait in squares a second (spec client-rates G2, G3, G7, I2; movement-combat M4).
//!
//! The game moves the player by the clip of its animation; until the clips are played the speed is the straight line the measured
//! speeds follow against the speed variable. Each line is anchored on the speed measured at the stock's neutral variables (walk 0.8,
//! run 0.65) and has the slope the lines of client-rates G2 fit.

use super::gait::Gait;

/// Client-rates G2: the walk variable and the run variable of the neutral player (healthy, shod, no load).
pub const NEUTRAL_WALK_VARIABLE: f64 = 0.8;
pub const NEUTRAL_RUN_VARIABLE: f64 = 0.65;

/// Client-rates G2: walking, running and sprinting at the neutral variables, in squares a second (steps of 0.036133, 0.070320 and
/// 0.087890 an update at 60 updates a second).
pub const NEUTRAL_WALK_SPEED: f64 = 2.168;
pub const NEUTRAL_RUN_SPEED: f64 = 4.219;
pub const NEUTRAL_SPRINT_SPEED: f64 = 5.2734;

/// Client-rates G2: how much each speed rises for one more of its variable (the slopes of the fitted lines).
const WALK_SPEED_PER_VARIABLE: f64 = 0.8985;
const RUN_SPEED_PER_VARIABLE: f64 = 2.8585;
const SPRINT_SPEED_PER_VARIABLE: f64 = 3.0487;

/// Player-locomotion PL-V1: sneaking is a different clip. At full endurance and the neutral variables the sneaking walk measured 1.8086
/// to 1.8164 and the sneaking run 3.3404 (golden `player-loco`, tags `sneak_walk_*`, `sneak_run_N`; the camera suite read 1.813 and
/// 3.334), against 2.168 and 4.219 for the plain gaits. Client-rates G7 had 1.641 and 2.989, taken at endurance level 2 (PL-V1).
const SNEAK_WALK_SHARE: f64 = 1.8125 / NEUTRAL_WALK_SPEED;
const SNEAK_RUN_SHARE: f64 = 3.337 / NEUTRAL_RUN_SPEED;

/// Client-rates I2: the leg injury (its size) above which the limping clips play, and the speeds measured with a hurt leg.
const LIMP_FROM_INJURY: f64 = 0.1;
/// (injury size, walk, run) in squares a second; the floor is the last row.
const LIMP_SPEEDS: [(f64, f64, f64); 4] =
	[(0.0, 2.168, 4.219), (0.191, 2.051, 3.692), (0.679, 1.348, 1.817), (1.586, 0.996, 0.996)];

/// The straight-line speed of a gait for its variable.
fn line(
	gait: Gait,
	walk_variable: f64,
	run_variable: f64,
) -> f64 {
	match gait {
		Gait::Walk => {
			NEUTRAL_WALK_SPEED + WALK_SPEED_PER_VARIABLE * (walk_variable - NEUTRAL_WALK_VARIABLE)
		}
		Gait::Run => {
			NEUTRAL_RUN_SPEED + RUN_SPEED_PER_VARIABLE * (run_variable - NEUTRAL_RUN_VARIABLE)
		}
		Gait::Sprint => {
			NEUTRAL_SPRINT_SPEED + SPRINT_SPEED_PER_VARIABLE * (run_variable - NEUTRAL_RUN_VARIABLE)
		}
	}
}

/// Client-rates I2: the speed with a leg hurt by `injury_size`, between the measured rows and never below the last one.
fn limping_speed(
	gait: Gait,
	injury_size: f64,
) -> f64 {
	let column = |row: &(f64, f64, f64)| match gait {
		Gait::Walk => row.1,
		Gait::Run | Gait::Sprint => row.2,
	};
	let speed = LIMP_SPEEDS
		.windows(2)
		.find(|pair| injury_size <= pair[1].0)
		.map(|pair| {
			let share = (injury_size - pair[0].0) / (pair[1].0 - pair[0].0);
			column(&pair[0]) + share * (column(&pair[1]) - column(&pair[0]))
		})
		.unwrap_or_else(|| column(&LIMP_SPEEDS[LIMP_SPEEDS.len() - 1]));
	if gait == Gait::Sprint {
		// A sprint with a hurt leg was only measured at injury 1.586, where it plays the run clip; below that it keeps its usual share
		// of the run (unconfirmed).
		return speed * NEUTRAL_SPRINT_SPEED / NEUTRAL_RUN_SPEED;
	}
	speed
}

/// What the speed reads of the player.
#[derive(Debug, Clone, Copy)]
pub struct SpeedInputs {
	pub gait: Gait,
	pub sneaking: bool,
	pub walk_variable: f64,
	pub run_variable: f64,
	/// The signed walk injury variable (movement-combat V6).
	pub walk_injury: f64,
}

/// The steady speed of the player's gait in squares a second.
pub fn steady_speed(inputs: &SpeedInputs) -> f64 {
	let healthy_gait = if inputs.sneaking && inputs.gait == Gait::Sprint {
		// Sneaking, the sprint key plays the run clip (client-rates G7).
		Gait::Run
	} else {
		inputs.gait
	};
	let speed = if inputs.walk_injury.abs() > LIMP_FROM_INJURY {
		limping_speed(healthy_gait, inputs.walk_injury.abs())
	} else {
		line(healthy_gait, inputs.walk_variable, inputs.run_variable)
	};
	if !inputs.sneaking {
		return speed;
	}
	match healthy_gait {
		Gait::Walk => speed * SNEAK_WALK_SHARE,
		Gait::Run | Gait::Sprint => speed * SNEAK_RUN_SHARE,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn speed(
		gait: Gait,
		sneaking: bool,
		walk_variable: f64,
		run_variable: f64,
		walk_injury: f64,
	) -> f64 {
		steady_speed(&SpeedInputs {
			gait,
			sneaking,
			walk_variable,
			run_variable,
			walk_injury,
		})
	}

	fn neutral(gait: Gait) -> f64 {
		speed(gait, false, 0.8, 0.65, 0.0)
	}

	/// Client-rates G2 and movement-combat M4: walk 2.168, run 4.219, sprint 5.273 at the neutral variables.
	#[test]
	fn the_neutral_player_moves_at_the_measured_speeds() {
		assert!((neutral(Gait::Walk) - 2.168).abs() < 1e-9);
		assert!((neutral(Gait::Run) - 4.219).abs() < 1e-9);
		assert!((neutral(Gait::Sprint) - 5.273).abs() < 0.001);
	}

	/// Client-rates G2: the lines fit every stretch of `vars.lua` within 3 percent (the table of the walk, run and sprint rows).
	#[test]
	fn the_lines_follow_the_measured_stretches_within_three_percent() {
		let walk = [(0.65, 2.051), (0.511, 1.934), (0.393, 1.816), (0.2, 1.641)];
		for (variable, measured) in walk {
			let got = speed(Gait::Walk, false, variable, 0.65, 0.0);
			assert!(
				(got - measured).abs() / measured < 0.03,
				"walk {variable}: {got} against {measured}"
			);
		}
		let run = [
			(1.0, 5.216),
			(0.9, 4.922),
			(0.5, 3.809),
			(0.384, 3.458),
			(0.266, 3.106),
			(0.03, 2.462),
		];
		for (variable, measured) in run {
			let got = speed(Gait::Run, false, 0.8, variable, 0.0);
			assert!(
				(got - measured).abs() / measured < 0.03,
				"run {variable}: {got} against {measured}"
			);
		}
		let sprint = [(1.0, 6.328), (0.9, 6.035), (0.5, 4.805)];
		for (variable, measured) in sprint {
			let got = speed(Gait::Sprint, false, 0.8, variable, 0.0);
			assert!(
				(got - measured).abs() / measured < 0.03,
				"sprint {variable}: {got} against {measured}"
			);
		}
	}

	/// Player-locomotion PL-V1: the sneaking walk and run at full endurance.
	#[test]
	fn sneaking_is_slower_and_the_sprint_key_plays_the_run() {
		assert!((speed(Gait::Walk, true, 0.8, 0.65, 0.0) - 1.8125).abs() < 0.01);
		assert!((speed(Gait::Run, true, 0.8, 0.65, 0.0) - 3.337).abs() < 0.01);
		assert_eq!(
			speed(Gait::Sprint, true, 0.8, 0.65, 0.0),
			speed(Gait::Run, true, 0.8, 0.65, 0.0)
		);
	}

	/// Client-rates I2: the injured speeds at the four measured leg injuries, and the floor.
	#[test]
	fn a_hurt_leg_slows_by_the_measured_rows_down_to_a_floor() {
		for (injury, walk, run) in LIMP_SPEEDS.iter().skip(1) {
			assert!((speed(Gait::Walk, false, 0.8, 0.5, *injury) - walk).abs() < 1e-9);
			assert!((speed(Gait::Run, false, 0.8, 0.5, -*injury) - run).abs() < 1e-9);
		}
		assert!((speed(Gait::Walk, false, 0.8, 0.0, 3.0) - 0.996).abs() < 1e-9);
	}

	#[test]
	fn a_small_injury_keeps_the_healthy_clip() {
		assert_eq!(speed(Gait::Walk, false, 0.8, 0.65, 0.1), neutral(Gait::Walk));
	}
}
