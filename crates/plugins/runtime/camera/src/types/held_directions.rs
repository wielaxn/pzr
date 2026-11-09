//! The four directions of the picture a key pans toward.

use pz_render_shared::projection::screen_units_to_world;

/// The four directions of the picture a key pans toward.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeldDirections {
	pub up: bool,
	pub down: bool,
	pub left: bool,
	pub right: bool,
}

impl HeldDirections {
	/// The direction on screen as (right, down), each -1, 0 or 1.
	pub fn on_screen(self) -> (f64, f64) {
		let axis =
			|positive: bool, negative: bool| f64::from(i8::from(positive) - i8::from(negative));
		(axis(self.right, self.left), axis(self.down, self.up))
	}
}

impl HeldDirections {
	/// The direction of the held keys in the world's axes (east, south), a vector of length 1, or (0, 0) when nothing is held or the keys
	/// cancel. The world's axes run diagonally across the picture; two keys give a diagonal on the screen of the same length.
	pub fn world_direction(self) -> (f64, f64) {
		let (right, down) = self.on_screen();
		if right == 0.0 && down == 0.0 {
			return (0.0, 0.0);
		}
		let (east, south) = screen_units_to_world(right, down);
		let length = east.hypot(south);
		(east / length, south / length)
	}
}
