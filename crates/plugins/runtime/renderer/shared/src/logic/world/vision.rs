//! The player's field of view in the open: a cone about the facing direction and a circle around the player
//! (spec render.visibility.cone.001, `spec/render/visibility.md` F1).
//!
//! Lines of sight blocked by walls are not modelled yet, so inside buildings and behind them this field is wider
//! than the stock one. Squares outside it are drawn black (`spec/render/lighting.md` Li3).

use crate::scene::Facing;

/// F1: every square within this many tiles of the player is seen. The measured bracket is 3.16 to 3.61 tiles
/// (the nearest square that was not seen was 3.61 away, the farthest always seen 3.16); the middle is used.
const NEAR_RADIUS_TILES: f64 = 3.385;
/// F1: the cone's half angle in degrees. Squares up to 72.9 degrees from the facing were all seen and none beyond
/// 74.74 degrees; the middle is used.
const CONE_HALF_ANGLE_DEGREES: f64 = 73.82;

/// The player's place and facing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Viewpoint {
	pub x: f64,
	pub y: f64,
	/// The level the player stands on.
	pub level: i32,
	pub facing: Facing,
}

impl Viewpoint {
	/// Whether the square at (x, y) on `level` has been in the player's view: inside the field of view and on the
	/// player's own level (the lit lamps of other levels are not drawn: in the oracle's roof scene, where the player
	/// stands one level above the lamps, none of them showed its overlay).
	pub fn sees_square_on(
		&self,
		x: i32,
		y: i32,
		level: i32,
	) -> bool {
		level == self.level && self.sees_square(x, y)
	}

	/// Whether the square at (x, y) is inside the field of view; the square's middle is the point tested.
	pub fn sees_square(
		&self,
		x: i32,
		y: i32,
	) -> bool {
		let dx = f64::from(x) + 0.5 - self.x;
		let dy = f64::from(y) + 0.5 - self.y;
		let distance = dx.hypot(dy);
		if distance <= NEAR_RADIUS_TILES {
			return true;
		}
		let (fx, fy) = self.facing.direction();
		let cosine = ((dx * fx + dy * fy) / distance).clamp(-1.0, 1.0);
		cosine.acos().to_degrees() <= CONE_HALF_ANGLE_DEGREES
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn looking(facing: Facing) -> Viewpoint {
		Viewpoint {
			x: 100.5,
			y: 100.5,
			level: 0,
			facing,
		}
	}

	#[test]
	fn squares_close_to_the_player_are_seen_in_every_direction() {
		let view = looking(Facing::South);
		for (dx, dy) in [(0, -3), (-3, 0), (2, -2), (0, 3)] {
			assert!(view.sees_square(100 + dx, 100 + dy), "{dx},{dy}");
		}
	}

	#[test]
	fn far_squares_are_seen_inside_the_cone_and_not_behind() {
		let view = looking(Facing::South);
		assert!(view.sees_square(100, 110), "straight ahead");
		assert!(view.sees_square(108, 108), "45 degrees to the side");
		assert!(!view.sees_square(100, 90), "straight behind");
		assert!(!view.sees_square(110, 99), "beyond 74 degrees");
	}

	#[test]
	fn a_square_on_another_level_is_not_in_view() {
		assert!(looking(Facing::South).sees_square_on(100, 105, 0));
		assert!(!looking(Facing::South).sees_square_on(100, 105, 1));
	}

	#[test]
	fn the_cone_turns_with_the_facing() {
		assert!(looking(Facing::East).sees_square(110, 100));
		assert!(!looking(Facing::East).sees_square(90, 100));
		assert!(looking(Facing::North).sees_square(100, 90));
	}
}
