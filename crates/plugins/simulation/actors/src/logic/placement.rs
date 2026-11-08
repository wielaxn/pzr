//! Where a character stands and which way it faces, in world squares.
//!
//! Two plain components shared by every kind of character (a zombie is moved by its own rules, a player by the client's
//! reports). Positions are exact: the square a character stands on is the floor of each coordinate, and the middle of
//! the square (3, 5) is (3.5, 5.5). The level counts up from the ground.

use std::f64::consts::PI;

/// Where a character stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
	/// East-west, in squares; larger is further east.
	pub x: f64,
	/// North-south, in squares; larger is further south.
	pub y: f64,
	/// The level, 0 on the ground.
	pub level: i32,
}

impl Position {
	/// The middle of the square `(x, y)` on `level`.
	pub fn middle_of_square(
		x: i32,
		y: i32,
		level: i32,
	) -> Position {
		Position {
			x: f64::from(x) + 0.5,
			y: f64::from(y) + 0.5,
			level,
		}
	}

	/// The whole-number square this position lies on (the floor of each coordinate).
	pub fn square(self) -> (i32, i32, i32) {
		(self.x.floor() as i32, self.y.floor() as i32, self.level)
	}

	/// Flat distance to another position, in squares, ignoring the level.
	pub fn flat_distance_to(
		self,
		other: Position,
	) -> f64 {
		(other.x - self.x).hypot(other.y - self.y)
	}
}

/// The direction a character faces, as an angle in radians of the direction `(dx, dy)` in the plane of the squares
/// (east is 0, south is a quarter turn).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Facing(pub f64);

impl Facing {
	/// Facing along the direction `(dx, dy)`.
	pub fn along(
		dx: f64,
		dy: f64,
	) -> Facing {
		Facing(dy.atan2(dx))
	}

	/// The angle between this facing and the direction `(dx, dy)`, in degrees from 0 to 180.
	pub fn degrees_off(
		self,
		dx: f64,
		dy: f64,
	) -> f64 {
		let wanted = dy.atan2(dx);
		let mut difference = (wanted - self.0).rem_euclid(2.0 * PI);
		if difference > PI {
			difference = 2.0 * PI - difference;
		}
		difference.to_degrees()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_square_of_a_position_is_its_floor_also_below_zero() {
		let position = Position {
			x: -0.25,
			y: 7.99,
			level: 1,
		};
		assert_eq!(position.square(), (-1, 7, 1));
	}

	#[test]
	fn the_angle_between_facings_wraps_the_short_way_round() {
		let facing = Facing::along(1.0, 0.0);
		assert!((facing.degrees_off(0.0, 1.0) - 90.0).abs() < 1e-9);
		assert!((facing.degrees_off(-1.0, 0.001) - 180.0).abs() < 0.1);
		let nearly_west = Facing(PI - 0.01);
		assert!(nearly_west.degrees_off(-1.0, -0.01) < 2.0);
	}
}
