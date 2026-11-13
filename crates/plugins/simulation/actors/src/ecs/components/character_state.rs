//! What a character is doing, as the Lua asks about it.

/// The states of a character the Lua reads (`isAiming`, `isSneaking`, `isPlayerMoving`, `isAsleep`, `isDead`). The plugin that owns the rule
/// writes the flag it owns: the player plugin writes `aiming`, `sneaking` and `moving` every tick; nothing writes `asleep` or `dead` yet, because
/// there is no sleep or death rule, so they stay false. A character without the component answers false to all five.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CharacterState {
	/// The aim input is held (the player plugin's aiming flag).
	pub aiming: bool,
	/// The sneak flag, which stays through standing, walking and running.
	pub sneaking: bool,
	/// The character moves by its own input this tick: it has a gait.
	pub moving: bool,
	pub asleep: bool,
	pub dead: bool,
}
