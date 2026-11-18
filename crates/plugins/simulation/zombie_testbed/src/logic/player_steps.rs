//! The sound a player's footstep makes (spec `sim/noise-hearing.md` N1, ledger `sim.noise.footsteps.001`).
//!
//! The animation announces a footstep with the gait's name; the step is announced to the world with chance one in two (one in four sneaking) as a sound
//! at the player's square whose radius and volume are 7 walking, 11 running, 14 sprinting and 4 sneaking, halved and rounded down inside a room.
//! Not built: barefoot, the Lightfoot and Nimble levels and other surfaces (N1 "What changes the walking radius"), which change the radius.

use pz_zombies::{Sound, SoundSource};

/// How far, and how loud, a footstep of each gait carries (N1, oracle).
const WALK_RADIUS: u32 = 7;
const RUN_RADIUS: u32 = 11;
const SPRINT_RADIUS: u32 = 14;
const SNEAK_RADIUS: u32 = 4;
/// The chance a step is announced: one in two, one in four sneaking (N1; the rate per second it gives is the oracle's within 15 percent).
const STEP_ANNOUNCED_CHANCE: f64 = 0.5;
const SNEAK_STEP_ANNOUNCED_CHANCE: f64 = 0.25;

/// The radius (and volume) of the footstep the animation named `gait`, and the chance it is announced; `None` for a gait the oracle did not measure.
pub fn step_carry(gait: &str) -> Option<(u32, f64)> {
	match gait {
		"walk" => Some((WALK_RADIUS, STEP_ANNOUNCED_CHANCE)),
		"run" => Some((RUN_RADIUS, STEP_ANNOUNCED_CHANCE)),
		"sprint" => Some((SPRINT_RADIUS, STEP_ANNOUNCED_CHANCE)),
		"sneak_walk" | "sneak_run" => Some((SNEAK_RADIUS, SNEAK_STEP_ANNOUNCED_CHANCE)),
		_ => None,
	}
}

/// The sound of a step at `square` of `level` for a gait that carries `radius`, inside a room or not.
pub fn step_sound(
	square: (i32, i32, i32),
	radius: u32,
	in_room: bool,
) -> Sound {
	let carried = if in_room {
		radius / 2
	} else {
		radius
	};
	Sound {
		x: square.0,
		y: square.1,
		level: square.2,
		radius: carried,
		volume: carried,
		source: SoundSource::Player,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// N1: radius = volume 7 walking, 11 running, 14 sprinting, 4 sneaking (both sneak gaits).
	#[test]
	fn each_gait_carries_its_measured_radius() {
		assert_eq!(step_carry("walk").map(|c| c.0), Some(7));
		assert_eq!(step_carry("run").map(|c| c.0), Some(11));
		assert_eq!(step_carry("sprint").map(|c| c.0), Some(14));
		assert_eq!(step_carry("sneak_walk").map(|c| c.0), Some(4));
		assert_eq!(step_carry("sneak_run").map(|c| c.0), Some(4));
		assert_eq!(step_carry("strafe"), None);
		assert_eq!(step_carry(""), None);
	}

	// N1: inside a room the radius is halved and rounded down (7 gives 3).
	#[test]
	fn a_step_in_a_room_carries_half_as_far_rounded_down() {
		let outside = step_sound((10, 20, 0), 7, false);
		let inside = step_sound((10, 20, 0), 7, true);
		assert_eq!((outside.radius, outside.volume), (7, 7));
		assert_eq!((inside.radius, inside.volume), (3, 3));
		assert_eq!((inside.x, inside.y, inside.level), (10, 20, 0));
		assert_eq!(inside.source, SoundSource::Player);
	}
}
