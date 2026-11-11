//! The squares just ahead of the player: ten squares within two of his own that count as can-see when he could see them, whatever the narrow
//! cone says (`spec/render/lighting-grid.md` LG9).

use crate::scene::Facing;

/// The offsets (east, south) of the ten squares for a facing. y grows to the south. Every list is symmetric about its facing
/// (checked by `tests/oracle/render/lighting/check_lighting_new.py`, `FORCED_VIEW`).
pub fn squares_just_ahead(facing: Facing) -> [(i32, i32); 10] {
	match facing {
		Facing::North => [
			(-1, 0),
			(-1, -1),
			(0, -1),
			(1, -1),
			(1, 0),
			(-2, -2),
			(-1, -2),
			(0, -2),
			(1, -2),
			(2, -2),
		],
		Facing::NorthWest => [
			(-1, 1),
			(-1, 0),
			(-1, -1),
			(0, -1),
			(1, -1),
			(-2, 0),
			(-2, -1),
			(-2, -2),
			(-1, -2),
			(0, -2),
		],
		Facing::West => [
			(0, 1),
			(-1, 1),
			(-1, 0),
			(-1, -1),
			(0, -1),
			(-2, 2),
			(-2, 1),
			(-2, 0),
			(-2, -1),
			(-2, -2),
		],
		Facing::SouthWest => {
			[(1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, 2), (-1, 2), (-2, 2), (-2, 1), (-2, 0)]
		}
		Facing::South => {
			[(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (2, 2), (1, 2), (0, 2), (-1, 2), (-2, 2)]
		}
		Facing::SouthEast => {
			[(-1, 1), (0, 1), (1, 1), (1, 0), (1, -1), (2, 0), (2, 1), (2, 2), (1, 2), (0, 2)]
		}
		Facing::East => {
			[(0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (2, -2), (2, -1), (2, 0), (2, 1), (2, 2)]
		}
		Facing::NorthEast => {
			[(-1, -1), (0, -1), (1, -1), (1, 0), (1, 1), (0, -2), (1, -2), (2, -2), (2, -1), (2, 0)]
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const FACINGS: [Facing; 8] = [
		Facing::North,
		Facing::NorthEast,
		Facing::East,
		Facing::SouthEast,
		Facing::South,
		Facing::SouthWest,
		Facing::West,
		Facing::NorthWest,
	];

	#[test]
	fn lg9_every_list_has_ten_distinct_squares_within_two_of_the_player() {
		for facing in FACINGS {
			let squares = squares_just_ahead(facing);
			let mut distinct = squares.to_vec();
			distinct.sort_unstable();
			distinct.dedup();
			assert_eq!(distinct.len(), 10, "{facing:?}");
			assert!(
				squares
					.iter()
					.all(|(dx, dy)| dx.abs() <= 2 && dy.abs() <= 2 && (*dx, *dy) != (0, 0)),
				"{facing:?}"
			);
		}
	}

	#[test]
	fn lg9_every_list_is_symmetric_about_its_facing() {
		for facing in FACINGS {
			let (fx, fy) = facing.direction();
			// the mirror about the line through the player along the facing
			let mirror = |(dx, dy): (i32, i32)| {
				let (x, y) = (f64::from(dx), f64::from(dy));
				let along = x * fx + y * fy;
				let (mx, my) = (2.0 * along * fx - x, 2.0 * along * fy - y);
				(mx.round() as i32, my.round() as i32)
			};
			let squares = squares_just_ahead(facing);
			for square in squares {
				assert!(
					squares.contains(&mirror(square)),
					"{facing:?}: {square:?} has no mirror image"
				);
			}
		}
	}

	#[test]
	fn lg9_the_squares_lie_in_front_of_the_player() {
		for facing in FACINGS {
			let (fx, fy) = facing.direction();
			let in_front = squares_just_ahead(facing)
				.iter()
				.filter(|(dx, dy)| f64::from(*dx) * fx + f64::from(*dy) * fy > -1e-9)
				.count();
			assert!(
				in_front >= 8,
				"{facing:?}: only {in_front} of ten squares are level with or ahead of the player"
			);
		}
	}
}
