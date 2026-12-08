//! What a traversal state does to the character's movement and collision (player-states PS15; player-traversal TV5, TV16).

const HIT_REACTION: &str = "hitreaction";
const FENCE: &str = "climbfence";
const COLLIDE: &str = "collide";
const FALLING: &str = "falling";
const KNOCKED_DOWN: &str = "knockeddown";
const GET_UP: &str = "getup";
const WALL: &str = "climbwall";
const WINDOW: &str = "climbwindow";
const ROPE_UP: &str = "climbrope";
const ROPE_DOWN: &str = "climbdownrope";
const LADDER_UP: &str = "climbladder";
const LADDER_DOWN: &str = "climbladderdown";

/// The states that ignore movement (PS15): the keys give the gait the animation reads and move nothing. The seven deferred climbing
/// states (the animation's own travel moves the character: TV41), the downed states, and the open-window and close-window states, which block
/// movement while they run (world-interaction WI12).
const IGNORING_MOVEMENT: [&str; 13] = [
	FENCE,
	WALL,
	WINDOW,
	ROPE_UP,
	ROPE_DOWN,
	LADDER_UP,
	LADDER_DOWN,
	"knockeddown",
	"falldown",
	"onground",
	"getup",
	"openwindow",
	"closewindow",
];

/// The states in which the character is down (TV28c): the knock-down, the get-up and the downed pose.
const LYING_DOWN: [&str; 4] = [KNOCKED_DOWN, GET_UP, "falldown", "onground"];

/// The states in which the character is not collidable from the moment it enters (TV5: the vault, until its half; TV16: ropes and ladders).
const NOT_COLLIDABLE: [&str; 5] = [FENCE, ROPE_UP, ROPE_DOWN, LADDER_UP, LADDER_DOWN];

/// The states in which the character is climbing: it does not fall (TF1).
const CLIMBING: [&str; 7] = [FENCE, WALL, WINDOW, ROPE_UP, ROPE_DOWN, LADDER_UP, LADDER_DOWN];

fn is_one_of(
	state: &str,
	states: &[&str],
) -> bool {
	states.iter().any(|name| name.eq_ignore_ascii_case(state))
}

/// PS15: the state ignores movement.
pub fn ignores_movement(state: &str) -> bool {
	is_one_of(state, &IGNORING_MOVEMENT)
}

/// PK11: a character in the hit reaction is not pushed by others.
pub fn is_hit_reaction(state: &str) -> bool {
	state.to_ascii_lowercase().starts_with(HIT_REACTION)
}

/// TV28c: the character is knocked down, getting up or lying on the ground: the keys are not read in these states.
pub fn is_lying_down(state: &str) -> bool {
	is_one_of(state, &LYING_DOWN)
}

/// TF1: the state is a climb: the character in it does not fall.
pub fn is_climbing(state: &str) -> bool {
	is_one_of(state, &CLIMBING)
}

/// TV5, TV16: the character is not collidable while it is in this state, unless an event of a node says otherwise.
pub fn is_not_collidable(state: &str) -> bool {
	is_one_of(state, &NOT_COLLIDABLE)
}

pub fn is_collide(state: &str) -> bool {
	state.eq_ignore_ascii_case(COLLIDE)
}

pub fn is_falling(state: &str) -> bool {
	state.eq_ignore_ascii_case(FALLING)
}

pub fn is_knocked_down(state: &str) -> bool {
	state.eq_ignore_ascii_case(KNOCKED_DOWN)
}

pub fn is_get_up(state: &str) -> bool {
	state.eq_ignore_ascii_case(GET_UP)
}

pub fn is_fence(state: &str) -> bool {
	state.eq_ignore_ascii_case(FENCE)
}

pub fn is_wall(state: &str) -> bool {
	state.eq_ignore_ascii_case(WALL)
}

pub fn is_window(state: &str) -> bool {
	state.eq_ignore_ascii_case(WINDOW)
}

pub fn is_rope(state: &str) -> bool {
	is_one_of(state, &[ROPE_UP, ROPE_DOWN])
}

pub fn is_ladder(state: &str) -> bool {
	is_one_of(state, &[LADDER_UP, LADDER_DOWN])
}

pub fn is_ladder_down(state: &str) -> bool {
	state.eq_ignore_ascii_case(LADDER_DOWN)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_climbing_and_downed_states_ignore_movement_and_the_gaits_do_not() {
		for state in ["climbFence", "climbwall", "climbwindow", "climbrope", "climbdownrope"] {
			assert!(ignores_movement(state), "{state}");
		}
		for state in [
			"climbLadder",
			"climbLadderDown",
			"knockeddown",
			"getup",
			"onground",
			"openwindow",
			"closewindow",
		] {
			assert!(ignores_movement(state), "{state}");
		}
		for state in ["idle", "movement", "run", "sprint", "collide", "falling", "bumped"] {
			assert!(!ignores_movement(state), "{state}");
		}
	}

	#[test]
	fn the_knock_down_the_get_up_and_the_downed_pose_are_lying_down_and_the_landing_is_not() {
		for state in ["knockeddown", "getUp", "onground", "falldown"] {
			assert!(is_lying_down(state), "{state}");
		}
		for state in ["falling", "collide", "climbFence", "idle", "run"] {
			assert!(!is_lying_down(state), "{state}");
		}
	}

	#[test]
	fn a_vault_a_rope_and_a_ladder_are_not_collidable_and_a_window_climb_is() {
		assert!(is_not_collidable("climbFence") && is_not_collidable("climbLadderDown"));
		assert!(!is_not_collidable("climbwindow") && !is_not_collidable("climbwall"));
	}

	// player-collision PK11: the hit reaction states (the bite, the death clip) make the character unpushable; the other states do not.
	// ledger: zombie.crowd.pushplayer.001
	#[test]
	fn the_hit_reaction_states_are_hit_reactions() {
		for state in ["hitreaction", "hitreaction-bite", "hitreaction-endDeath"] {
			assert!(is_hit_reaction(state), "{state}");
		}
		for state in ["idle", "movement", "onground", "falldown"] {
			assert!(!is_hit_reaction(state), "{state}");
		}
	}
}
