//! Which sides of the player's square the interact key looks at, and in which order (spec player-interaction PI3).

use std::f64::consts::FRAC_PI_4;

use pz_collision::Side;

/// The eight directions the player can face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing8 {
	North,
	NorthEast,
	East,
	SouthEast,
	South,
	SouthWest,
	West,
	NorthWest,
}

impl Facing8 {
	/// The direction nearest to a facing angle (radians, east 0, south a quarter turn).
	pub fn of_angle(angle: f64) -> Facing8 {
		const ORDER: [Facing8; 8] = [
			Facing8::East,
			Facing8::SouthEast,
			Facing8::South,
			Facing8::SouthWest,
			Facing8::West,
			Facing8::NorthWest,
			Facing8::North,
			Facing8::NorthEast,
		];
		let step = (angle / FRAC_PI_4).round() as i64;
		ORDER[step.rem_euclid(8) as usize]
	}
}

/// The sides to look at: those the player faces first in the order the fractions of its place decide, then the sides behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SidesToTry {
	pub in_front: Vec<Side>,
	pub behind: Vec<Side>,
}

/// PI3: for a straight facing the facing side, then the opposite one behind. For a diagonal the two sides it points at, the nearer edge of the square
/// first (the fraction of the place inside the square decides it), then their opposites behind in the same order.
pub fn sides_to_try(
	facing: Facing8,
	fraction_x: f64,
	fraction_y: f64,
) -> SidesToTry {
	let in_front = match facing {
		Facing8::North => vec![Side::North],
		Facing8::South => vec![Side::South],
		Facing8::West => vec![Side::West],
		Facing8::East => vec![Side::East],
		Facing8::NorthWest => ordered(Side::North, Side::West, fraction_y < fraction_x),
		Facing8::NorthEast => ordered(Side::North, Side::East, fraction_y < 1.0 - fraction_x),
		Facing8::SouthEast => ordered(Side::South, Side::East, 1.0 - fraction_y < 1.0 - fraction_x),
		Facing8::SouthWest => ordered(Side::South, Side::West, 1.0 - fraction_y < fraction_x),
	};
	let behind = in_front.iter().map(|side| opposite(*side)).collect();
	SidesToTry {
		in_front,
		behind,
	}
}

/// The vertical side and the horizontal one, the vertical first when it is the nearer.
fn ordered(
	vertical: Side,
	horizontal: Side,
	vertical_is_nearer: bool,
) -> Vec<Side> {
	if vertical_is_nearer {
		vec![vertical, horizontal]
	} else {
		vec![horizontal, vertical]
	}
}

fn opposite(side: Side) -> Side {
	match side {
		Side::North => Side::South,
		Side::South => Side::North,
		Side::West => Side::East,
		Side::East => Side::West,
	}
}

#[cfg(test)]
mod tests {
	use std::f64::consts::{FRAC_PI_2, PI};

	use super::*;

	#[test]
	fn an_angle_gives_the_nearest_of_the_eight_directions() {
		assert_eq!(Facing8::of_angle(0.0), Facing8::East);
		assert_eq!(Facing8::of_angle(FRAC_PI_2), Facing8::South);
		assert_eq!(Facing8::of_angle(PI), Facing8::West);
		assert_eq!(Facing8::of_angle(-FRAC_PI_2), Facing8::North);
		assert_eq!(Facing8::of_angle(-FRAC_PI_4 * 3.0), Facing8::NorthWest);
		assert_eq!(Facing8::of_angle(FRAC_PI_4 * 3.0), Facing8::SouthWest);
		assert_eq!(Facing8::of_angle(FRAC_PI_4 + 0.1), Facing8::SouthEast);
	}

	// spec: PI3: a straight facing tries its side first and the opposite one behind.
	#[test]
	fn a_straight_facing_tries_its_side_and_the_one_behind() {
		let tried = sides_to_try(Facing8::North, 0.5, 0.5);
		assert_eq!((tried.in_front, tried.behind), (vec![Side::North], vec![Side::South]));
		let tried = sides_to_try(Facing8::East, 0.5, 0.5);
		assert_eq!((tried.in_front, tried.behind), (vec![Side::East], vec![Side::West]));
	}

	// spec: PI3: north-west: north first when the y fraction is less than the x fraction, else west.
	#[test]
	fn north_west_tries_the_nearer_edge_first() {
		assert_eq!(sides_to_try(Facing8::NorthWest, 0.8, 0.2).in_front, [Side::North, Side::West]);
		assert_eq!(sides_to_try(Facing8::NorthWest, 0.2, 0.8).in_front, [Side::West, Side::North]);
	}

	// spec: PI3: north-east uses 1 minus x.
	#[test]
	fn north_east_uses_one_minus_x() {
		assert_eq!(sides_to_try(Facing8::NorthEast, 0.2, 0.2).in_front, [Side::North, Side::East]);
		assert_eq!(sides_to_try(Facing8::NorthEast, 0.8, 0.5).in_front, [Side::East, Side::North]);
	}

	// spec: PI3: south-east uses 1 minus x and 1 minus y; south-west uses 1 minus y.
	#[test]
	fn the_southern_diagonals_mirror_the_fractions() {
		assert_eq!(sides_to_try(Facing8::SouthEast, 0.2, 0.8).in_front, [Side::South, Side::East]);
		assert_eq!(sides_to_try(Facing8::SouthEast, 0.8, 0.2).in_front, [Side::East, Side::South]);
		assert_eq!(sides_to_try(Facing8::SouthWest, 0.8, 0.8).in_front, [Side::South, Side::West]);
		assert_eq!(sides_to_try(Facing8::SouthWest, 0.2, 0.2).in_front, [Side::West, Side::South]);
	}

	// spec: PI3: the sides behind a diagonal facing are the opposites of those in front, in the same order.
	#[test]
	fn the_sides_behind_a_diagonal_are_the_opposites() {
		let tried = sides_to_try(Facing8::NorthWest, 0.8, 0.2);
		assert_eq!(tried.behind, [Side::South, Side::East]);
	}
}
