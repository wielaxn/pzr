//! The character states the shipped Lua fetches and compares (`IdleState.instance()`, `getCurrentState()`): one object per state, the same object from both
//! calls, printing as the state's full name (probe `CL_cleanup`: the played character stands in the idle state, moves in the movement state and aims in the aim
//! state; the object printed is `zombie.ai.states.IdleState`).

use pz_lua::{Exception, Lua, Return};

/// The states with a state object: the class name the Lua global has and the full name the object prints as.
pub const CHARACTER_STATES: [(&str, &str); 12] = [
	("ClimbDownState", "ClimbDownState"),
	("ClimbOverFenceState", "ClimbOverFenceState"),
	("ClimbOverWallState", "ClimbOverWallState"),
	("ClimbState", "ClimbState"),
	("ClimbThroughWindowState", "ClimbThroughWindowState"),
	("CloseWindowState", "CloseWindowState"),
	("FishingState", "FishingState"),
	("ForceOpenState", "ForceOpenState"),
	(IDLE_STATE, "zombie.ai.states.IdleState"),
	("OpenWindowState", "OpenWindowState"),
	(AIM_STATE, "zombie.ai.states.PlayerAimState"),
	(MOVEMENT_STATE, "zombie.ai.states.player.PlayerMovementState"),
];

/// The state of a character who aims.
pub const AIM_STATE: &str = "PlayerAimState";
/// The state of a character who walks, runs or sneaks by its own input.
pub const MOVEMENT_STATE: &str = "PlayerMovementState";
/// The state of a character who stands.
pub const IDLE_STATE: &str = "IdleState";

/// The object of a state: reading it twice gives values that compare equal.
pub fn state_object(
	lua: &Lua,
	class: &str,
) -> Result<Return, Exception> {
	let printed = CHARACTER_STATES
		.iter()
		.find(|(name, _)| *name == class)
		.map(|(_, printed)| *printed)
		.ok_or_else(|| Exception(format!("{class} is not a character state")))?;
	lua.java_enum_value(class, printed).map(Return::Value).map_err(|why| Exception(why.to_string()))
}
