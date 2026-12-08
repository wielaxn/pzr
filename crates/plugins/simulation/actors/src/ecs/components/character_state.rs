//! What a character is doing, as the Lua asks about it.

/// The states of a character the Lua reads (`isAiming`, `isSneaking`, `isPlayerMoving`, `isAsleep`, `isDead`, `isInitiateAttack`,
/// `isAttackStarted`, `isDoShove`, `isDoStomp`) and the run flag the stop calls of
/// the timed action read. The plugin that owns the rule writes the flag it owns: the player plugin writes `aiming`, `sneaking`, `moving` and
/// `running` every tick, the animation plugin the four attack flags; nothing writes `asleep` or `dead` yet, because
/// there is no sleep or death rule, so they stay false. A character without the component answers false to all five.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CharacterState {
	/// The aim input is held (the player plugin's aiming flag).
	pub aiming: bool,
	/// The sneak flag, which stays through standing, walking and running.
	pub sneaking: bool,
	/// The character moves by its own input this tick: it has a gait.
	pub moving: bool,
	/// The movement is a run or a sprint (the gait is not a walk).
	pub running: bool,
	/// A movement key is held (the player's own input asks for a move, whether or not a path steers the character too).
	pub pressed_movement: bool,
	/// A press was accepted and the machine has not taken it yet (the animation variable `initiateAttack`).
	pub initiate_attack: bool,
	/// The attack's animation plays (the animation variable `AttackAnim`; `isAttackStarted` and `isPerformingAttackAnimation` read it).
	pub attack_started: bool,
	/// A swing, a shove, a stomp or a pistol whip animation plays (`isPerformingHostileAnimation`): the player aims while it does (player-aiming AIM-A5).
	pub performing_hostile_animation: bool,
	/// The attack is a shove (the animation variable `bDoShove`).
	pub do_shove: bool,
	/// The attack is a stomp (the animation variable `bDoStomp`).
	pub do_stomp: bool,
	pub asleep: bool,
	pub dead: bool,
}
