//! How a character takes part in the separation of characters.

use pz_collision::logic::separation::PLAYER_WIDTH;

/// How a character takes part in the separation of characters (PK10, PK11).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Separation {
	pub width: f64,
	/// It pushes others and is stopped by their bodies. A ghost, a character lying down or a falling zombie is not solid.
	pub solid: bool,
	/// Others push it. A character in the hit reaction or a melee swing is not pushable.
	pub pushable: bool,
}

impl Separation {
	/// A standing player.
	pub const PLAYER: Separation = Separation {
		width: PLAYER_WIDTH,
		solid: true,
		pushable: true,
	};
}
