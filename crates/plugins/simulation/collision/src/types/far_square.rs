//! What lies on the far side of a fence, for a character that vaults it.

/// What lies on the far side of a fence, for a character that vaults it (player-traversal TF7, TF8, player-interaction PI7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FarSquare {
	/// The square is loaded.
	pub exists: bool,
	/// The square holds water.
	pub water: bool,
	/// The square has a solid floor, or stairs.
	pub solid_floor: bool,
	/// A solid object fills the square (a tree, a wall block).
	pub blocked: bool,
	/// A see-through solid object fills the square (a counter): the vault does not carry across it.
	pub counter: bool,
}

impl FarSquare {
	/// Plain open ground.
	pub const OPEN_GROUND: FarSquare = FarSquare {
		exists: true,
		water: false,
		solid_floor: true,
		blocked: false,
		counter: false,
	};

	/// PI7, TF7: the character may land there.
	pub fn is_safe(&self) -> bool {
		// pzr:dev D450 no vault when a solid object fills the far square: the vault would end inside it
		self.exists && !self.water && self.solid_floor && !self.blocked
	}
}
