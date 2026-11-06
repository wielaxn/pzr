//! Who an input belongs to: the local player, and the controller that produced it.

/// The index of a local player on this machine. The single player is [`LocalPlayerId::FIRST`]; several local players
/// (docs/plans/extensions.md, "Local splitscreen idea") are the same type with other numbers. Nothing in the client
/// reads a global "the player".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct LocalPlayerId(pub u8);

impl LocalPlayerId {
	/// The first local player, the only one today.
	pub const FIRST: LocalPlayerId = LocalPlayerId(0);

	/// The index as a number, for tables kept per player.
	pub fn index(self) -> usize {
		usize::from(self.0)
	}
}

/// A game controller. The number stays the same for as long as the controller is plugged in and is never reused by
/// another controller during a run, so it can name a controller in bindings and in "player joined" decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ControllerId(pub u32);

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_first_local_player_is_player_zero_and_is_the_default() {
		assert_eq!(LocalPlayerId::FIRST, LocalPlayerId(0));
		assert_eq!(LocalPlayerId::default(), LocalPlayerId::FIRST);
		assert_eq!(LocalPlayerId(3).index(), 3);
	}
}
