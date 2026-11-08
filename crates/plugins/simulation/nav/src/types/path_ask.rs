//! One request for a route, as a character's system hands it to the path service.

use pz_entities::hecs::Entity;
use pz_world::SquarePos;

use crate::logic::Actor;

/// A character asks for a route from the centre of one square to the centre of another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathAsk {
	/// The character that asks; its answer is dropped if it is gone when the answer is due.
	pub character: Entity,
	/// The kind of character, which decides which rules apply.
	pub actor: Actor,
	/// The square the character stands on.
	pub start: SquarePos,
	/// The square it wants to reach.
	pub goal: SquarePos,
}
