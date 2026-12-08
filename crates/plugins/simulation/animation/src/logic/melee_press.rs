//! The press of a melee swing: when it is accepted, and the animation variables an accepted press sets (spec player-combat PA2, PA3, PA14, PA25;
//! weapon-melee WM1, WM4).

use pz_actors::logic::combat::attack_kind::AttackKind;

use crate::ecs::components::animation_variables::AnimationVariables;

/// The states of the player's action group a press is accepted in. Most have a transition into the melee state (the group's `to_melee` files) or
/// into a shove state, so that the variables the press sets are taken by the machine in the same update. `run` has the shove transitions and goes to
/// `strafe` in the update the aim state turns on, so the press of that update is accepted there and the swing is taken one update later (weapon-melee
/// PB1: a button down at the update the aim state turns on starts its swing at that update).
const MELEE_ENTRY_STATES: [&str; 6] = ["aim", "idle", "movement", "run", "sprint", "strafe"];

/// The variable the machine's transition into an attack state waits for.
pub const INITIATE_ATTACK: &str = "initiateAttack";
/// The variable that is true from the start of a swing's node to its end.
pub const ATTACK_ANIM: &str = "AttackAnim";
/// The variables that are true while a shove, a stomp or a pistol whip plays.
pub const SHOVE_ANIM: &str = "ShoveAnim";
pub const STOMP_ANIM: &str = "StompAnim";
pub const PISTOL_WHIP_ANIM: &str = "PistolWhipAnim";
/// The variable the attack nodes choose by: which swing of the weapon.
pub const ATTACK_TYPE: &str = "AttackType";
/// The variable of a critical swing.
pub const CRITICAL_HIT: &str = "CriticalHit";
/// The variable of a swing at a target on the floor.
pub const AIM_FLOOR_ANIM: &str = "AimFloorAnim";
/// The variable of a swing at a target that faces away.
pub const ATTACK_FROM_BEHIND: &str = "AttackFromBehind";
/// Set once the attack's collision check has been taken: a second check of the same attack (two nodes of the swing blend for a moment) is not taken
/// (player-combat PA16 (10): the attack is flagged as attacked so that it is not repeated).
pub const ATTACK_COLLISION_CHECKED: &str = "AttackCollisionChecked";
/// The speed scale of every attack node.
pub const COMBAT_SPEED: &str = "CombatSpeed";
/// The blend of the swing's variations: left (negative), none, right (positive).
pub const ATTACK_VARIATION_X: &str = "AttackVariationX";
pub const ATTACK_VARIATION_Y: &str = "AttackVariationY";
/// The shove and stomp flags the machine's shove and stomp states read; `bShoveAiming` chooses the shove of an aiming player.
pub const DO_SHOVE: &str = "bDoShove";
pub const SHOVE_AIMING: &str = "bShoveAiming";
pub const DO_STOMP: &str = "bDoStomp";

/// Whether the machine's state takes the press of a swing.
pub fn state_takes_a_press(state: &str) -> bool {
	MELEE_ENTRY_STATES.contains(&state)
}

/// The variables of an accepted press (PA2, PA3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwingVariables {
	pub kind: AttackKind,
	pub critical: bool,
	pub on_floor: bool,
	pub from_behind: bool,
	/// The press is a shove: the shove key, a click with nothing in the hands, or a click at a target closer than the weapon's minimum range (PA3).
	pub shove: bool,
	/// The shove is a stomp at a zombie on the floor (PA3 2).
	pub stomp: bool,
	/// The shove is made while the player aims: the machine takes the aiming shove state (`bShoveAiming`).
	pub shove_aiming: bool,
	pub combat_speed: f32,
	pub variation: f32,
}

impl SwingVariables {
	/// Writes the variables the machine and the nodes read, and raises `initiateAttack`.
	pub fn write_to(
		&self,
		variables: &mut AnimationVariables,
	) {
		variables.set_text(ATTACK_TYPE, self.kind.variable_text());
		variables.set_flag(CRITICAL_HIT, self.critical);
		variables.set_flag(AIM_FLOOR_ANIM, self.on_floor);
		variables.set_flag(ATTACK_FROM_BEHIND, self.from_behind);
		variables.set_number(COMBAT_SPEED, self.combat_speed);
		variables.set_number(ATTACK_VARIATION_X, self.variation);
		variables.set_number(ATTACK_VARIATION_Y, 0.0);
		variables.set_flag(ATTACK_COLLISION_CHECKED, false);
		variables.set_flag(DO_SHOVE, self.shove);
		variables.set_flag(SHOVE_AIMING, self.shove && self.shove_aiming);
		variables.set_flag(DO_STOMP, self.stomp);
		variables.set_flag(INITIATE_ATTACK, true);
	}
}

/// The states of the player's action group that play an attack: the swing, the shot, the shove and the stomp states.
const ATTACK_STATES: [&str; 8] = [
	"melee",
	"ranged",
	"shove",
	"shoveAim",
	"shoveWithFirearm",
	"shoveWithHandgun",
	"stomp",
	"grappleGrab",
];

/// Whether the machine is in a state that plays an attack, as its current state or as a child.
pub fn in_an_attack_state(
	current: &str,
	children: &[String],
) -> bool {
	ATTACK_STATES.contains(&current)
		|| children.iter().any(|child| ATTACK_STATES.contains(&child.as_str()))
}

/// Whether an attack's variables are still set after it ended: the kind is the mark of a press.
pub fn attack_variables_are_set(variables: &AnimationVariables) -> bool {
	variables.is_set(ATTACK_TYPE)
}

/// PA25: the end of the attack clears the attack variables and the kind returns to none. The attack's nodes choose by these variables, so this is
/// done once the machine has left the attack state; the end of the swing's animation only clears `initiateAttack` and `AttackAnim`.
pub fn clear_attack_variables(variables: &mut AnimationVariables) {
	variables.set_flag(INITIATE_ATTACK, false);
	variables.set_flag(ATTACK_ANIM, false);
	variables.set_flag(CRITICAL_HIT, false);
	variables.set_flag(AIM_FLOOR_ANIM, false);
	variables.set_flag(ATTACK_FROM_BEHIND, false);
	variables.set_flag(ATTACK_COLLISION_CHECKED, false);
	variables.set_flag(DO_SHOVE, false);
	variables.set_flag(SHOVE_AIMING, false);
	variables.set_flag(DO_STOMP, false);
	variables.clear(ATTACK_TYPE);
}

/// The variation of a swing: a third each of a left variation (-1.0 to -0.5), none and a right variation (0.5 to 1.0), from two draws in `[0, 1)`.
pub fn attack_variation(
	which: f64,
	within: f64,
) -> f32 {
	const LEFT_THIRD: f64 = 1.0 / 3.0;
	const RIGHT_THIRD: f64 = 2.0 / 3.0;
	let magnitude = 0.5 + 0.5 * within;
	if which < LEFT_THIRD {
		-magnitude as f32
	} else if which < RIGHT_THIRD {
		0.0
	} else {
		magnitude as f32
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn only_the_states_with_a_way_into_the_melee_state_take_a_press() {
		assert!(state_takes_a_press("aim") && state_takes_a_press("idle") && state_takes_a_press("run"));
		assert!(!state_takes_a_press("hitreaction") && !state_takes_a_press("knockeddown"));
		assert!(!state_takes_a_press("melee"));
	}

	#[test]
	fn the_attack_states_are_found_as_the_current_state_or_a_child() {
		assert!(in_an_attack_state("aim", &["actions".to_owned(), "melee".to_owned()]));
		assert!(in_an_attack_state("shove", &[]));
		assert!(!in_an_attack_state("aim", &["actions".to_owned()]));
	}

	#[test]
	fn the_variation_is_left_none_or_right_by_thirds() {
		assert_eq!(attack_variation(0.1, 0.0), -0.5);
		assert_eq!(attack_variation(0.1, 1.0), -1.0);
		assert_eq!(attack_variation(0.5, 0.7), 0.0);
		assert_eq!(attack_variation(0.9, 0.0), 0.5);
	}

	#[test]
	fn an_accepted_press_raises_initiate_attack_and_the_end_clears_it() {
		let mut variables = AnimationVariables::default();
		SwingVariables {
			kind: AttackKind::Overhead,
			critical: true,
			on_floor: false,
			from_behind: false,
			shove: false,
			stomp: false,
			shove_aiming: false,
			combat_speed: 1.1,
			variation: 0.0,
		}
		.write_to(&mut variables);
		assert!(variables.flag(INITIATE_ATTACK) && variables.flag(CRITICAL_HIT));
		assert_eq!(variables.text(ATTACK_TYPE), "overhead");
		assert!((variables.number(COMBAT_SPEED) - 1.1).abs() < 1e-6);
		clear_attack_variables(&mut variables);
		assert!(!variables.flag(INITIATE_ATTACK) && !variables.flag(CRITICAL_HIT));
		assert_eq!(variables.text(ATTACK_TYPE), "");
	}
}
