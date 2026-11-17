//! The keys held in the last update, whatever state the character is in.

/// What the player's keys ask for in the last update (player-traversal TV28): a state that does not read the keys for the gait (the vault keeps
/// it) still lets the get-up that follows see what is held now.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeldKeys {
	/// A movement key is held.
	pub moving: bool,
	/// The run key is held, or the run is forced on by a toggle; the sprint key alone is not (measured: a sprint stumble gets up the walking way).
	pub hurrying: bool,
}
