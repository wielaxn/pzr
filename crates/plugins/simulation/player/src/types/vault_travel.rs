//! A fence vault in progress.

use pz_collision::{Axis, Side};

/// A fence vault in progress (player-traversal TV4): the side of the fence the character crosses, which fixes the axis it moves along and the
/// direction it faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VaultTravel {
	pub side: Side,
}

impl VaultTravel {
	/// The axis the vault moves the character along.
	pub fn axis(self) -> Axis {
		self.side.axis()
	}

	/// The direction the character faces from the second update of the vault on (TV4 a).
	pub fn facing_angle(self) -> f64 {
		self.side.facing_angle()
	}
}
