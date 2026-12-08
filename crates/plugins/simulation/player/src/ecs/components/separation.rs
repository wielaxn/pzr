//! How a character takes part in the separation of characters.

use pz_collision::logic::separation::{PLAYER_WIDTH, ZOMBIE_WIDTH};

/// How a character takes part in the separation of characters (PK10, PK11).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Separation {
	pub width: f64,
	/// It pushes others and is stopped by their bodies. A ghost, a character lying down or a falling zombie is not solid.
	pub solid: bool,
	/// Others push it. A character in the hit reaction or a melee swing is not pushable.
	pub pushable: bool,
	/// It holds on to the one it attacks or eats: it pushes no character that stands still (PK11) and nobody pushes it (PK15).
	pub holding: bool,
}

impl Separation {
	/// A standing player.
	pub const PLAYER: Separation = Separation {
		width: PLAYER_WIDTH,
		solid: true,
		pushable: true,
		holding: false,
	};

	/// A standing zombie (PK10: its width is 0.3).
	pub const ZOMBIE: Separation = Separation {
		width: ZOMBIE_WIDTH,
		solid: true,
		pushable: true,
		holding: false,
	};
}
