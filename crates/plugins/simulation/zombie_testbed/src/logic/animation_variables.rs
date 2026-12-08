//! The animation variables a zombie's fight state sets, so the action state machine plays the stagger, the fall and the lying nodes of
//! the install's data (spec `render/animation-ragdoll.md` AR10, AR11, `render/animation-state.md` AS-Z).
//!
//! The machine is data: the zombie action group's transitions read these variables and the nodes pick their clip by them. This module
//! only says which variable the fight state stands for.

use pz_animation::AnimationVariables;
use pz_zombies::{FightState, LastHit};

/// The value of the attack-position variable for a hit from the front and for every other hit.
const ATTACK_FRONT: &str = "FRONT";
const ATTACK_BEHIND: &str = "BEHIND";
/// A time greater than zero for the stagger state's delay timer while the fight says the zombie still staggers; the state ends when it reads 0.
const STILL_STAGGERING: f32 = 1.0;

/// What the animation variables of a zombie say about its fight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZombieVariables {
	pub stagger_back: bool,
	pub knocked_down: bool,
	pub dead: bool,
	pub on_floor: bool,
	/// The delay timer the stagger state waits for.
	pub state_delay: f32,
	/// The force of the last hit (it chooses between the small and the full stagger).
	pub hit_force: f32,
	pub attack_from_front: bool,
	/// The name of the zombie's own state that the machine's get-up transitions wait for (`falldown`, `onground`, `getup`...).
	pub real_state: &'static str,
}

impl ZombieVariables {
	/// The variables of a zombie in `fight`, with the last hit it took and whether its health is gone.
	// pzr:dev D1501 the direction of a hit is front or behind only (the facing rule of the hit's damage); the left and right nodes of the stagger are never chosen
	pub fn of(
		fight: FightState,
		last_hit: Option<LastHit>,
		dead: bool,
	) -> ZombieVariables {
		let staggering = matches!(fight, FightState::StaggeredBack { .. });
		let down = matches!(fight, FightState::Falling { .. } | FightState::Lying { .. });
		ZombieVariables {
			stagger_back: staggering,
			knocked_down: down,
			dead: dead || fight == FightState::Dead,
			on_floor: matches!(fight, FightState::Lying { .. }),
			state_delay: if staggering {
				STILL_STAGGERING
			} else {
				0.0
			},
			hit_force: last_hit.map_or(0.0, |hit| hit.hit_force),
			attack_from_front: last_hit.is_none_or(|hit| hit.attacker_in_front),
			real_state: real_state_name(fight),
		}
	}

	/// Writes the variables the zombie's action group and animation set read.
	// pzr:dev D1502 the machine is told the zombie is a client's and which state the fight is in, so the get-up waits for the fight's measured lying time; how the original links the two is not specified
	pub fn write_to(
		&self,
		variables: &mut AnimationVariables,
	) {
		variables.set_flag("bStaggerBack", self.stagger_back);
		variables.set_flag("bKnockedDown", self.knocked_down);
		variables.set_flag("bDead", self.dead);
		variables.set_flag("bOnFloor", self.on_floor);
		variables.set_number("stateEventDelayTimer", self.state_delay);
		variables.set_number("hitForce", self.hit_force);
		variables.set_text(
			"playerAttackPosition",
			if self.attack_from_front {
				ATTACK_FRONT
			} else {
				ATTACK_BEHIND
			},
		);
		variables.set_flag("FromBehind", !self.attack_from_front);
		variables.set_flag("bClient", true);
		variables.set_text("realState", self.real_state);
	}
}

/// The name the machine's transitions know the fight state by.
fn real_state_name(fight: FightState) -> &'static str {
	match fight {
		FightState::StaggeredBack {
			..
		} => "staggerback",
		FightState::Falling {
			..
		}
		| FightState::Dead => "falldown",
		FightState::Lying {
			..
		} => "onground",
		FightState::GettingUp {
			..
		} => "getup",
		_ => "idle",
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_actors::combat::hit_on_zombie::ZombieHitPart;
	use pz_core::Tick;

	fn hit(front: bool) -> LastHit {
		LastHit {
			hit_force: 1.5,
			stagger_time_mod: 0.375,
			part: ZombieHitPart::UpperTorso,
			attacker_in_front: front,
		}
	}

	#[test]
	fn a_free_zombie_sets_nothing_and_a_staggering_one_the_stagger() {
		let free = ZombieVariables::of(FightState::Free, None, false);
		assert!(!free.stagger_back && !free.knocked_down && !free.dead && free.state_delay == 0.0);
		let staggering = ZombieVariables::of(
			FightState::StaggeredBack {
				until: Tick(10),
				away: (1.0, 0.0),
				after_attack: false,
			},
			Some(hit(false)),
			false,
		);
		assert!(
			staggering.stagger_back
				&& staggering.state_delay > 0.0
				&& !staggering.attack_from_front
		);
		assert_eq!(staggering.hit_force, 1.5);
	}

	#[test]
	fn a_fall_and_a_death_set_their_flags() {
		let falling = ZombieVariables::of(
			FightState::Falling {
				until: Tick(10),
				lies_for_s: 2.0,
			},
			None,
			false,
		);
		assert!(falling.knocked_down && !falling.on_floor);
		let lying = ZombieVariables::of(
			FightState::Lying {
				until: Tick(10),
			},
			None,
			false,
		);
		assert!(lying.knocked_down && lying.on_floor && lying.real_state == "onground");
		let getting_up = ZombieVariables::of(
			FightState::GettingUp {
				until: Tick(10),
			},
			None,
			false,
		);
		assert!(
			!getting_up.knocked_down && !getting_up.on_floor && getting_up.real_state == "getup"
		);
		let dead = ZombieVariables::of(FightState::Dead, Some(hit(true)), true);
		assert!(dead.dead && !dead.stagger_back);
	}
}
