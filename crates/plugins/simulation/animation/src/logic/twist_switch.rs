//! Whether a person's spine twist is applied, and with what weight (animation-clips AC19a).

use crate::ecs::components::twist_switch::TwistSwitch;

/// AC19a: the shoulder twist weight while aiming and otherwise (measured on a walking and a running turn).
const AIMING_WEIGHT: f32 = 1.0;
const OTHERWISE_WEIGHT: f32 = 0.75;
/// AC19a: without the aim the twist is applied while the target twist is more than this many degrees.
const APPLIES_OVER_DEGREES: f32 = 1.0;
/// AC19a: the action states during which a person is not twisted: attacking, knocked down, getting up and performing a timed action. The
/// names are those of the player's states in the install. While the aim input is held the main state stays `aim` through a swing and a
/// timed action, which run as its child states (the aim state's child tags), so the children are read as well as the main state: measured
/// on the stock for the timed action (eating), a swing and `getup` (the twist-states run).
const UNTWISTED_STATES: [&str; 9] = [
	"melee",
	"ranged",
	"shove",
	"shoveAim",
	"shoveWithFirearm",
	"shoveWithHandgun",
	"knockeddown",
	"getup",
	"actions",
];

fn forbids_twist(state: &str) -> bool {
	UNTWISTED_STATES.iter().any(|untwisted| untwisted.eq_ignore_ascii_case(state))
}

/// What the switch depends on.
#[derive(Debug, Clone, Copy)]
pub struct TwistFacts<'a> {
	pub aiming: bool,
	pub sneaking: bool,
	/// The action state the character is in.
	pub state: &'a str,
	/// Its child states that are running (an aimed swing, a timed action).
	pub children: &'a [String],
	/// The target twist in radians (the signed turn from the body angle to the wanted angle).
	pub target_twist: f32,
}

/// AC19a: the twist is off in the states that forbid it; otherwise on while aiming with weight 1; otherwise off while sneaking and on when the
/// target twist is more than a degree, with weight 0.75. (The stock's sneak weight is 0.6 but a sneak is never twisted in this rule, so
/// that value is not needed.)
pub fn twist_switch(facts: &TwistFacts<'_>) -> TwistSwitch {
	let forbidden = std::iter::once(facts.state)
		.chain(facts.children.iter().map(String::as_str))
		.any(forbids_twist);
	let on = !forbidden
		&& (facts.aiming
			|| (!facts.sneaking && facts.target_twist.to_degrees().abs() > APPLIES_OVER_DEGREES));
	TwistSwitch {
		on,
		weight: if facts.aiming {
			AIMING_WEIGHT
		} else {
			OTHERWISE_WEIGHT
		},
		aiming: facts.aiming,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn facts(
		aiming: bool,
		sneaking: bool,
		state: &str,
		degrees: f32,
	) -> TwistFacts<'_> {
		TwistFacts {
			aiming,
			sneaking,
			state,
			children: &[],
			target_twist: degrees.to_radians(),
		}
	}

	#[test]
	fn aiming_twists_with_full_weight_whatever_the_target() {
		let switch = twist_switch(&facts(true, false, "aim", 0.0));
		assert!(switch.on && switch.aiming && switch.weight == 1.0);
	}

	#[test]
	fn a_turn_of_more_than_a_degree_twists_with_three_quarters() {
		let switch = twist_switch(&facts(false, false, "movement", 79.0));
		assert!(switch.on && !switch.aiming && switch.weight == 0.75);
		assert!(!twist_switch(&facts(false, false, "movement", 0.9)).on);
		assert!(!twist_switch(&facts(false, false, "movement", 0.0)).on);
	}

	#[test]
	fn a_sneak_without_the_aim_is_not_twisted() {
		assert!(!twist_switch(&facts(false, true, "movement", 60.0)).on);
		assert!(twist_switch(&facts(true, true, "aim-sneak", 0.0)).on);
	}

	#[test]
	fn attacks_falls_get_ups_and_timed_actions_are_not_twisted() {
		for state in ["melee", "ranged", "shove", "knockeddown", "getup", "actions"] {
			assert!(!twist_switch(&facts(true, false, state, 30.0)).on, "{state}");
		}
	}

	/// The stock's aim state stays `aim` through an aimed swing and an eating action; the switch is off while one runs as a child, on again
	/// after, and off in `getup`.
	#[test]
	fn a_swing_or_a_timed_action_that_runs_as_a_child_of_the_aim_turns_the_twist_off() {
		let aim = |children: &[String], state: &str| {
			twist_switch(&TwistFacts {
				children,
				..facts(true, false, state, 0.0)
			})
		};
		assert!(!aim(&["actions".to_owned()], "aim").on);
		assert!(!aim(&["melee".to_owned()], "aim").on);
		assert!(!aim(&["turning".to_owned(), "ranged".to_owned()], "aim").on);
		let free = aim(&[], "aim");
		assert!(free.on && free.weight == 1.0);
		assert!(aim(&["turning".to_owned()], "aim").on, "a turn clip is not an action");
		assert!(!aim(&[], "getup").on);
	}
}
