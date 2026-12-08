//! The animation variables a zombie's movement sets, so the action state machine plays the gait of its walk type and the turn toward a sound
//! (spec `render/animation-state.md` AS-Z, `sim/noise-hearing.md` N6).
//!
//! The machine is data: the zombie action group's transitions read these variables and the walk nodes pick their clip by the walk type's name.

use pz_animation::AnimationVariables;
use pz_core::Tick;
use pz_zombies::{FightState, Mind, Phase, SpeedKind, ZombieStats};

/// What the animation variables say about how a zombie moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZombieMotion {
	/// The zombie is walking: its place changed since the last step and no fight state holds it.
	pub moving: bool,
	/// The zombie turns toward a sound before it walks (the alerted turn).
	pub alerted: bool,
	/// The zombie follows a character.
	pub has_target: bool,
	/// The zombie is a sprinter: its walk nodes of the sprint family apply.
	pub sprints: bool,
	/// The name of the walk the nodes are picked by.
	pub walk_type: &'static str,
}

impl ZombieMotion {
	/// The motion of a zombie with this `mind`, in `fight`, made as `stats`, at tick `now`; `moved` says its place changed since the last step.
	pub fn of(
		mind: &Mind,
		fight: FightState,
		stats: &ZombieStats,
		moved: bool,
		now: Tick,
	) -> ZombieMotion {
		ZombieMotion {
			moving: moved && matches!(fight, FightState::Free | FightState::Lunging { .. }),
			alerted: is_turning_toward_sound(mind, now),
			has_target: mind.target().is_some(),
			sprints: stats.kind == SpeedKind::Sprinter,
			walk_type: stats.walk_type,
		}
	}

	/// Writes the variables the zombie's action group and animation set read.
	// pzr:dev D1521 the machine is told the zombie is walking when its place changes and which walk type it has; the lunge, the attack and the thump states of the machine are not driven yet
	pub fn write_to(
		&self,
		variables: &mut AnimationVariables,
	) {
		variables.set_flag("bMovingNetwork", self.moving);
		variables.set_flag("alerted", self.alerted);
		variables.set_flag("bHasTarget", self.has_target);
		variables.set_flag("shouldSprint", self.sprints);
		variables.set_text("zombieWalkType", self.walk_type);
	}
}

/// The turn between leaving idle and setting off after a sound.
fn is_turning_toward_sound(
	mind: &Mind,
	now: Tick,
) -> bool {
	matches!(
		mind.phase,
		Phase::Reacting { turn_at, walk_at, .. } if now >= turn_at && now < walk_at
	)
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_actors::placement::{Facing, Position};
	use pz_core::WorldRng;
	use pz_zombies::{ZombieLore, ZombieTunables};

	fn shambler() -> ZombieStats {
		let mut rng = WorldRng::from_seed(2);
		let lore = ZombieLore {
			speed: pz_zombies::SpeedOption::Shamblers,
			..ZombieLore::STOCK
		};
		pz_zombies::new_zombie(
			&ZombieTunables::default(),
			&lore,
			false,
			Position {
				x: 0.0,
				y: 0.0,
				level: 0,
			},
			Facing::along(1.0, 0.0),
			&mut rng,
		)
		.2
	}

	// AS-Z: a zombie that moves walks by its walk type; one that stands does not.
	#[test]
	fn a_zombie_that_moves_walks_and_one_that_stands_does_not() {
		let stats = shambler();
		let walking = ZombieMotion::of(&Mind::idle(), FightState::Free, &stats, true, Tick(0));
		assert!(walking.moving && walking.walk_type.starts_with("slow"));
		let standing = ZombieMotion::of(&Mind::idle(), FightState::Free, &stats, false, Tick(0));
		assert!(!standing.moving && !standing.alerted && !standing.has_target && !standing.sprints);
	}

	// A zombie that is pushed back or down is not walking, whatever its place does.
	#[test]
	fn a_staggering_or_falling_zombie_does_not_walk() {
		let stats = shambler();
		let staggering = FightState::StaggeredBack {
			until: Tick(9),
			away: (1.0, 0.0),
			after_attack: false,
		};
		assert!(!ZombieMotion::of(&Mind::idle(), staggering, &stats, true, Tick(0)).moving);
		let lunging = FightState::Lunging {
			since: Tick(0),
		};
		assert!(ZombieMotion::of(&Mind::idle(), lunging, &stats, true, Tick(0)).moving);
	}

	// N6: the alerted turn is the time between leaving idle and walking.
	#[test]
	fn the_turn_toward_a_sound_lasts_from_turn_to_walk() {
		let stats = shambler();
		let mut mind = Mind::idle();
		mind.phase = Phase::Reacting {
			turn_at: Tick(10),
			walk_at: Tick(30),
			asked: true,
		};
		let at =
			|tick| ZombieMotion::of(&mind, FightState::Free, &stats, false, Tick(tick)).alerted;
		assert!(!at(9) && at(10) && at(29) && !at(30));
	}
}
