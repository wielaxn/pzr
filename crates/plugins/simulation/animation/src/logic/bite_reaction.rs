//! The variables of a character's bite reaction (spec player-danger DG2, DG9; player-states PS11).
//!
//! The reaction text and the flag that a reaction is wanted make the machine leave its state for the `hitreaction` states by the install's
//! transitions; the node of the `hitreaction-bite` state is chosen by the text, by sitting and by what is held.

use crate::ecs::components::animation_variables::AnimationVariables;
use pz_actors::zombie_attack::side::AttackSide;

/// The text of the reaction the data's transitions read.
const REACTION_TEXT: &str = "hitreaction";
/// The flag that a hit reaction is wanted.
const REACTION_WANTED: &str = "hashitreaction";
/// The text variable the nodes of the bite from behind read (the player's own is a text).
const FROM_BEHIND: &str = "fromBehind";
/// A counter of the updates since the reaction was set, so that a reaction the machine never entered is cleared and does not fire later.
const REACTION_AGE: &str = "pzrBiteReactionAge";
/// The states of the hit reactions all start with this.
const REACTION_STATE_PREFIX: &str = "hitreaction";
/// The updates a reaction waits for the machine to enter its state before it is dropped.
const UPDATES_TO_ENTER: f32 = 3.0;

/// Sets the reaction of a bite from `side`; a crawler's bite sets its own reaction at any side.
pub fn start_bite_reaction(
	variables: &mut AnimationVariables,
	side: AttackSide,
	from_crawler: bool,
) {
	variables.set_text(REACTION_TEXT, side.reaction_text(from_crawler));
	variables.set_flag(REACTION_WANTED, true);
	variables.set_text(
		FROM_BEHIND,
		if side == AttackSide::Behind {
			"true"
		} else {
			"false"
		},
	);
	variables.set_number(REACTION_AGE, 0.0);
}

/// Clears the reaction once the machine is out of the hit-reaction states, or when it never got in within a few updates.
pub fn finish_bite_reaction_if_over(
	variables: &mut AnimationVariables,
	state: &str,
) {
	if variables.text(REACTION_TEXT).is_empty() {
		return;
	}
	let age = variables.number(REACTION_AGE) + 1.0;
	variables.set_number(REACTION_AGE, age);
	let in_reaction = state.starts_with(REACTION_STATE_PREFIX);
	if in_reaction || age < UPDATES_TO_ENTER {
		return;
	}
	variables.set_text(REACTION_TEXT, "");
	variables.set_flag(REACTION_WANTED, false);
	variables.set_text(FROM_BEHIND, "false");
	variables.clear(REACTION_AGE);
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec DG2: right gives `BiteLEFT`, left `BiteRIGHT`, front and behind `Bite`; behind sets the from-behind text.
	#[test]
	fn the_reaction_text_follows_the_side() {
		for (side, text, behind) in [
			(AttackSide::Front, "Bite", "false"),
			(AttackSide::Behind, "Bite", "true"),
			(AttackSide::Right, "BiteLEFT", "false"),
			(AttackSide::Left, "BiteRIGHT", "false"),
		] {
			let mut variables = AnimationVariables::default();
			start_bite_reaction(&mut variables, side, false);
			assert_eq!(variables.text(REACTION_TEXT), text);
			assert_eq!(variables.text(FROM_BEHIND), behind);
			assert!(variables.flag(REACTION_WANTED));
		}
	}

	// spec DG9: a crawler's bite sets `CrawlerBite` at every side.
	#[test]
	fn a_crawlers_bite_sets_the_crawlers_text_at_every_side() {
		for side in [AttackSide::Front, AttackSide::Behind, AttackSide::Right, AttackSide::Left] {
			let mut variables = AnimationVariables::default();
			start_bite_reaction(&mut variables, side, true);
			assert_eq!(variables.text(REACTION_TEXT), "CrawlerBite", "{side:?}");
			assert!(variables.flag(REACTION_WANTED));
		}
	}

	#[test]
	fn the_reaction_is_cleared_when_the_machine_is_out_of_its_states_and_not_before() {
		let mut variables = AnimationVariables::default();
		start_bite_reaction(&mut variables, AttackSide::Front, false);
		for _ in 0..10 {
			finish_bite_reaction_if_over(&mut variables, "hitreaction-bite");
		}
		assert!(variables.flag(REACTION_WANTED));
		finish_bite_reaction_if_over(&mut variables, "idle");
		assert!(!variables.flag(REACTION_WANTED));
		assert_eq!(variables.text(REACTION_TEXT), "");
	}
}
