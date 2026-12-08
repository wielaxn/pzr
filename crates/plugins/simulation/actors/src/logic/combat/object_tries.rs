//! Which objects a swing tries at its collision moment: the square ahead and the edges the player's facing points at (spec `sim/weapon-melee.md` WM12).
//!
//! Plain functions over the player's facing angle. The tries are offsets from the player's square; the world says what each one holds.

use std::f64::consts::FRAC_PI_4;

/// An edge of the grid: the square that holds it (an offset from the swinger's square) and whether it is that square's north edge (else its west edge).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgeTry {
	pub dx: i32,
	pub dy: i32,
	pub north: bool,
}

/// The tries of one swing: the square ahead, then the edges, in the order the objects found are hit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectTries {
	/// The square ahead, as an offset from the swinger's square.
	pub ahead: (i32, i32),
	pub edges: Vec<EdgeTry>,
}

/// WM12: the compass step of a facing: `dx` is -1 for a west-ish facing (west, north-west, south-west), 1 for an east-ish one, else 0, and `dy` is -1 for a north-ish
/// facing, 1 for a south-ish one, else 0. The facing is the angle in radians, east 0 and south a quarter turn; the nearest of the eight compass directions counts.
pub fn compass_step(angle: f64) -> (i32, i32) {
	const STEPS: [(i32, i32); 8] =
		[(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
	let eighth = (angle / FRAC_PI_4).round() as i64;
	STEPS[eighth.rem_euclid(8) as usize]
}

/// WM12: the tries of a swing facing `angle`. The edges come in the order north-ish, south-ish, east-ish, west-ish: for a north-ish facing the north edge of the
/// swinger's own square, for a south-ish one the north edge of the square one south, for an east-ish one the west edge of the square one east, and for a west-ish
/// one the west edge of the swinger's own square. A diagonal facing so tries two edges and a straight one tries one.
pub fn object_tries(angle: f64) -> ObjectTries {
	let (dx, dy) = compass_step(angle);
	let mut edges = Vec::new();
	if dy < 0 {
		edges.push(EdgeTry {
			dx: 0,
			dy: 0,
			north: true,
		});
	}
	if dy > 0 {
		edges.push(EdgeTry {
			dx: 0,
			dy: 1,
			north: true,
		});
	}
	if dx > 0 {
		edges.push(EdgeTry {
			dx: 1,
			dy: 0,
			north: false,
		});
	}
	if dx < 0 {
		edges.push(EdgeTry {
			dx: 0,
			dy: 0,
			north: false,
		});
	}
	ObjectTries {
		ahead: (dx, dy),
		edges,
	}
}

#[cfg(test)]
mod tests {
	use std::f64::consts::{FRAC_PI_2, PI};

	use super::*;

	const NORTH_OWN: EdgeTry = EdgeTry {
		dx: 0,
		dy: 0,
		north: true,
	};
	const NORTH_OF_SOUTH: EdgeTry = EdgeTry {
		dx: 0,
		dy: 1,
		north: true,
	};
	const WEST_OF_EAST: EdgeTry = EdgeTry {
		dx: 1,
		dy: 0,
		north: false,
	};
	const WEST_OWN: EdgeTry = EdgeTry {
		dx: 0,
		dy: 0,
		north: false,
	};

	// weapon.melee.objects.001, WM12: the eight facings, the square ahead and the edges each tries.
	#[test]
	fn each_of_the_eight_facings_tries_the_square_and_the_edges_it_points_at() {
		let table: [(f64, (i32, i32), Vec<EdgeTry>); 8] = [
			(0.0, (1, 0), vec![WEST_OF_EAST]),
			(FRAC_PI_4, (1, 1), vec![NORTH_OF_SOUTH, WEST_OF_EAST]),
			(FRAC_PI_2, (0, 1), vec![NORTH_OF_SOUTH]),
			(3.0 * FRAC_PI_4, (-1, 1), vec![NORTH_OF_SOUTH, WEST_OWN]),
			(PI, (-1, 0), vec![WEST_OWN]),
			(-3.0 * FRAC_PI_4, (-1, -1), vec![NORTH_OWN, WEST_OWN]),
			(-FRAC_PI_2, (0, -1), vec![NORTH_OWN]),
			(-FRAC_PI_4, (1, -1), vec![NORTH_OWN, WEST_OF_EAST]),
		];
		for (angle, ahead, edges) in table {
			assert_eq!(
				object_tries(angle),
				ObjectTries {
					ahead,
					edges
				},
				"facing {angle}"
			);
		}
	}

	#[test]
	fn a_facing_between_two_directions_takes_the_nearest() {
		assert_eq!(compass_step(0.3), (1, 0));
		assert_eq!(compass_step(0.5), (1, 1));
		assert_eq!(compass_step(2.0 * PI + 0.1), (1, 0));
		assert_eq!(compass_step(-0.3), (1, 0));
	}
}
