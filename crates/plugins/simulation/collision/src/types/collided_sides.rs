//! The sides the last step was blocked on.

use super::side::Side;

/// The sides the last step was blocked on (the character's collided flags).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CollidedSides {
	pub north: bool,
	pub south: bool,
	pub west: bool,
	pub east: bool,
}

impl CollidedSides {
	pub fn any(self) -> bool {
		self.north || self.south || self.west || self.east
	}

	pub(crate) fn set(
		&mut self,
		side: Side,
	) {
		match side {
			Side::North => self.north = true,
			Side::South => self.south = true,
			Side::West => self.west = true,
			Side::East => self.east = true,
		}
	}

	pub fn has(
		self,
		side: Side,
	) -> bool {
		match side {
			Side::North => self.north,
			Side::South => self.south,
			Side::West => self.west,
			Side::East => self.east,
		}
	}
}
