//! The traversal variables of a player (player-traversal TV42): the 41 the nodes and the action group read that the locomotion does not
//! set. All of them are published at the start so a script or a trace sees them; an unset variable reads the same.

use crate::ecs::components::animation_variables::AnimationVariables;

pub const CLIMBING_FENCE: &str = "ClimbingFence";
pub const CLIMB_FENCE_STARTED: &str = "ClimbFenceStarted";
pub const CLIMB_FENCE_FINISHED: &str = "ClimbFenceFinished";
pub const CLIMB_FENCE_STRUGGLE: &str = "ClimbFenceStruggle";
pub const CLIMB_FENCE_READY_TO_RUN: &str = "ClimbFenceReadyToRun";
pub const CLIMB_FENCE_OUTCOME: &str = "ClimbFenceOutcome";
pub const VAULT_OVER_RUN: &str = "VaultOverRun";
pub const VAULT_OVER_SPRINT: &str = "VaultOverSprint";

pub const CLIMB_WINDOW_STARTED: &str = "ClimbWindowStarted";
pub const CLIMB_WINDOW_END: &str = "ClimbWindowEnd";
pub const CLIMB_WINDOW_FINISHED: &str = "ClimbWindowFinished";
pub const CLIMB_WINDOW_GET_UP_BACK: &str = "ClimbWindowGetUpBack";
pub const CLIMB_WINDOW_GET_UP_FRONT: &str = "ClimbWindowGetUpFront";
pub const CLIMB_WINDOW_OUTCOME: &str = "ClimbWindowOutcome";

pub const CLIMB_ROPE: &str = "ClimbRope";
pub const CAN_CLIMB_DOWN_ROPE: &str = "CanClimbDownRope";

pub const LADDER_DIRECTION: &str = "ladderDirection";
pub const CLIMB_LADDER_LOOP: &str = "climbLadderLoop";
pub const CLIMB_LADDER_END: &str = "climbLadderEnd";
pub const LADDER_MOVE_DOWN: &str = "ladderMoveDown";

/// What an outcome variable reads when the one who starts the traversal has not set it (player-traversal TV6).
pub const SUCCESS: &str = "success";
/// The other outcomes of a fence vault (TV6).
pub const OBSTACLE: &str = "obstacle";
pub const FALL: &str = "fall";

/// The severity a fall starts at: the first airborne node tests for it (TV37).
const FALL_SEVERITY_NONE: &str = "None";

/// The variables that are flags, false at the start.
const FLAGS: [&str; 34] = [
	CLIMBING_FENCE,
	CLIMB_FENCE_STARTED,
	CLIMB_FENCE_FINISHED,
	CLIMB_FENCE_STRUGGLE,
	CLIMB_FENCE_READY_TO_RUN,
	VAULT_OVER_RUN,
	VAULT_OVER_SPRINT,
	CLIMB_WINDOW_STARTED,
	CLIMB_WINDOW_END,
	CLIMB_WINDOW_FINISHED,
	CLIMB_WINDOW_GET_UP_BACK,
	CLIMB_WINDOW_GET_UP_FRONT,
	CLIMB_ROPE,
	CAN_CLIMB_DOWN_ROPE,
	CLIMB_LADDER_LOOP,
	CLIMB_LADDER_END,
	LADDER_MOVE_DOWN,
	"isClimbLoop",
	FALLING,
	HARD_FALL,
	SEVERE_FALL,
	LAND_LIGHT,
	LAND_ANIM_FINISHED,
	GET_UP_FROM_FALL,
	"bGetUpFromKnees",
	"bGetUpFromProne",
	FALL_ON_FRONT,
	KNOCKED_DOWN,
	ON_FLOOR,
	"bDead",
	BUMP_DONE,
	GET_UP_WALK,
	GET_UP_QUICK,
	"bUnderVehicle",
];

/// The variables that are texts, empty at the start.
const TEXTS: [&str; 5] =
	[CLIMB_FENCE_OUTCOME, CLIMB_WINDOW_OUTCOME, LADDER_DIRECTION, COLLIDE_TYPE, "PlayerVoiceSound"];

/// The countdown before a player on the ground gets up (player-states PS16).
const REANIMATE_TIMER: &str = "reanimateTimer";

/// The text of the collide type for a wall, the variable that holds it and the machine event of the hit (TF16).
pub const COLLIDE_TYPE: &str = "collideType";
pub const WALL: &str = "wall";
pub const COLLIDE_WITH_WALL: &str = "collideWithWall";

pub const FALLING: &str = "bFalling";
pub const HARD_FALL: &str = "bHardFall";
pub const SEVERE_FALL: &str = "bHardFall2";
pub const LAND_LIGHT: &str = "bLandLight";
pub const LAND_ANIM_FINISHED: &str = "bLandAnimFinished";
pub const KNOCKED_DOWN: &str = "bKnockedDown";
pub const FALL_ON_FRONT: &str = "fallOnFront";
pub const GET_UP_FROM_FALL: &str = "bGetUpFromFall";
pub const ON_FLOOR: &str = "bOnFloor";
/// A stumble's fall has happened: the get-up that follows is the scramble (TV28, TV40).
pub const BUMP_DONE: &str = "BumpDone";
/// The get-up leaves for a walk, and the faster one for a run, when the keys ask for it at the moment the get-up starts (TV28).
pub const GET_UP_WALK: &str = "getUpWalk";
pub const GET_UP_QUICK: &str = "getUpQuick";

/// The severity of the fall in progress (`None`, `Light`, `Hard`, `Severe`, `Lethal`).
pub const FALL_SPEED_SEVERITY: &str = "FallSpeedSeverity";

/// Publishes the 41 variables at their starting values.
pub fn publish_traversal_variables(variables: &mut AnimationVariables) {
	for flag in FLAGS {
		variables.set_flag(flag, false);
	}
	for text in TEXTS {
		variables.set_text(text, "");
	}
	variables.set_text(FALL_SPEED_SEVERITY, FALL_SEVERITY_NONE);
	variables.set_number(REANIMATE_TIMER, 0.0);
}

/// Puts these flags back to false.
pub fn turn_off(
	flags: &[&str],
	variables: &mut AnimationVariables,
) {
	for flag in flags {
		variables.set_flag(flag, false);
	}
}

/// Sets these flags.
pub fn turn_on(
	flags: &[&str],
	variables: &mut AnimationVariables,
) {
	for flag in flags {
		variables.set_flag(flag, true);
	}
}

/// Puts these texts back to empty.
pub fn empty(
	texts: &[&str],
	variables: &mut AnimationVariables,
) {
	for text in texts {
		variables.set_text(text, "");
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn forty_one_variables_are_published_each_once() {
		let mut variables = AnimationVariables::default();
		publish_traversal_variables(&mut variables);
		let mut names: Vec<&str> = FLAGS.iter().chain(TEXTS.iter()).copied().collect();
		names.push(FALL_SPEED_SEVERITY);
		names.push(REANIMATE_TIMER);
		assert_eq!(names.len(), 41);
		names.sort_by_key(|name| name.to_ascii_lowercase());
		names.dedup_by_key(|name| name.to_ascii_lowercase());
		assert_eq!(names.len(), 41, "no name is listed twice");
		assert!(names.iter().all(|name| variables.is_set(name)));
	}
}
