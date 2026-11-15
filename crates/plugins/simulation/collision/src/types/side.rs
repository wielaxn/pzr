//! A side of a square.

use super::axis::Axis;
use super::cell::Cell;

/// A side of a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
	North,
	South,
	West,
	East,
}

impl Side {
	/// The square on this side of `cell`.
	pub fn neighbour(
		self,
		cell: Cell,
	) -> Cell {
		match self {
			Side::North => (cell.0, cell.1 - 1),
			Side::South => (cell.0, cell.1 + 1),
			Side::West => (cell.0 - 1, cell.1),
			Side::East => (cell.0 + 1, cell.1),
		}
	}

	/// The axis a step across this side moves along.
	pub fn axis(self) -> Axis {
		match self {
			Side::North | Side::South => Axis::Down,
			Side::West | Side::East => Axis::Across,
		}
	}

	/// The direction of a step across this side as an angle (east 0, south a quarter turn: the game's facing angle).
	pub fn facing_angle(self) -> f64 {
		match self {
			Side::East => 0.0,
			Side::South => std::f64::consts::FRAC_PI_2,
			Side::West => std::f64::consts::PI,
			Side::North => -std::f64::consts::FRAC_PI_2,
		}
	}
}
