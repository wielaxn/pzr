//! The eight-way facing the picture's cut-away and field of view read, from the angle the player faces.

use std::f64::consts::FRAC_PI_4;

use pz_render_shared::scene::Facing;

/// The eight compass directions in order of the angle (east 0, then a quarter turn at a time towards south).
const BY_EIGHTH_TURN: [Facing; 8] = [
	Facing::East,
	Facing::SouthEast,
	Facing::South,
	Facing::SouthWest,
	Facing::West,
	Facing::NorthWest,
	Facing::North,
	Facing::NorthEast,
];

/// The compass direction nearest to `angle`, in radians of the direction `(east, south)`: east is 0 and south is a quarter turn.
pub fn eight_way_facing(angle: f64) -> Facing {
	let eighths = (angle / FRAC_PI_4).round() as i64;
	BY_EIGHTH_TURN[eighths.rem_euclid(8) as usize]
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_eight_directions_of_the_keys_give_their_compass_points() {
		let table = [
			(0.0, Facing::East),
			(45.0, Facing::SouthEast),
			(90.0, Facing::South),
			(135.0, Facing::SouthWest),
			(180.0, Facing::West),
			(-135.0, Facing::NorthWest),
			(-90.0, Facing::North),
			(-45.0, Facing::NorthEast),
		];
		for (degrees, wanted) in table {
			assert_eq!(eight_way_facing(f64::to_radians(degrees)), wanted, "{degrees}");
		}
	}

	#[test]
	fn an_angle_between_two_directions_goes_to_the_nearer_and_wraps() {
		assert_eq!(eight_way_facing(f64::to_radians(20.0)), Facing::East);
		assert_eq!(eight_way_facing(f64::to_radians(25.0)), Facing::SouthEast);
		assert_eq!(eight_way_facing(f64::to_radians(-170.0)), Facing::West);
		assert_eq!(eight_way_facing(f64::to_radians(540.0)), Facing::West);
	}
}
