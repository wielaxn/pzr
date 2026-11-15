//! The height of a character on a stairs and how the stairs slow it (spec player-locomotion PL-M3, PL-M4; player-traversal TV23).

use pz_world::{StairsFacing, StairsPart, StairsTile};

/// PL-M3: the whole step on a stairs square is this share of the step on flat ground.
pub const STAIRS_STEP_FACTOR: f64 = 0.75;

/// PL-M3: a step is slowed only when it is larger than this in either component (squares per update at 60 updates a second).
const SMALLEST_SLOWED_STEP: f64 = 0.01;

/// PL-M4: the height, in levels above the stairs' own level, at the low and the high end of each piece. Measured on the stairway of
/// the golden terrain run (4 of 4 heights within 0.002).
const BOTTOM_PIECE: (f64, f64) = (0.01, 0.4333);
const MIDDLE_PIECE: (f64, f64) = (0.4333, 0.7666);
const TOP_PIECE: (f64, f64) = (0.7666, 1.0);

/// PL-M4: the height above the stairs' level of a character at `place` (east, south) on the square of `tile`: it rises linearly from the
/// low end of the piece to its high end, along the direction the stairs climb. A place beyond the square's ends gives the nearer end.
pub fn stairs_height(
	tile: StairsTile,
	place: (f64, f64),
) -> f64 {
	let (low, high) = match tile.part {
		StairsPart::Bottom => BOTTOM_PIECE,
		StairsPart::Middle => MIDDLE_PIECE,
		StairsPart::Top => TOP_PIECE,
	};
	let distance_from_high_end = match tile.facing {
		StairsFacing::West => place.0 - place.0.floor(),
		StairsFacing::North => place.1 - place.1.floor(),
	};
	let along = (1.0 - distance_from_high_end).clamp(0.0, 1.0);
	low + (high - low) * along
}

/// PL-M3: `step` made on a stairs square: both components times [`STAIRS_STEP_FACTOR`] when either is larger than the smallest step that
/// is slowed.
pub fn slowed_on_stairs(step: (f64, f64)) -> (f64, f64) {
	if step.0.abs() > SMALLEST_SLOWED_STEP || step.1.abs() > SMALLEST_SLOWED_STEP {
		(step.0 * STAIRS_STEP_FACTOR, step.1 * STAIRS_STEP_FACTOR)
	} else {
		step
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn piece(
		part: StairsPart,
		facing: StairsFacing,
	) -> StairsTile {
		StairsTile {
			part,
			facing,
		}
	}

	/// PL-M4 (measured): z 0.126, 0.384, 0.597 and 0.861 at 0.273, 0.883 (bottom), 0.492 (middle) and 0.406 (top) of the way up.
	#[test]
	fn the_height_is_the_measured_one_at_four_points_of_the_climb() {
		let bottom = piece(StairsPart::Bottom, StairsFacing::North);
		let middle = piece(StairsPart::Middle, StairsFacing::North);
		let top = piece(StairsPart::Top, StairsFacing::North);
		// Going north the way along a piece is one minus the fraction of the square from its north edge.
		assert!((stairs_height(bottom, (5.5, 7.0 + (1.0 - 0.273))) - 0.126).abs() < 0.002);
		assert!((stairs_height(bottom, (5.5, 7.0 + (1.0 - 0.883))) - 0.384).abs() < 0.002);
		assert!((stairs_height(middle, (5.5, 6.0 + (1.0 - 0.492))) - 0.597).abs() < 0.002);
		assert!((stairs_height(top, (5.5, 5.0 + (1.0 - 0.406))) - 0.861).abs() < 0.002);
	}

	#[test]
	fn the_pieces_meet_end_to_end_and_the_climb_runs_towards_the_west_too() {
		let top_west = piece(StairsPart::Top, StairsFacing::West);
		assert!(
			(stairs_height(top_west, (9.0, 3.5)) - 1.0).abs() < 1e-12,
			"the high end is the west edge"
		);
		let bottom_west = piece(StairsPart::Bottom, StairsFacing::West);
		assert!((stairs_height(bottom_west, (9.999, 3.5)) - 0.01).abs() < 0.001);
		let middle = piece(StairsPart::Middle, StairsFacing::West);
		assert!((stairs_height(middle, (4.0, 0.5)) - 0.7666).abs() < 1e-12);
		assert!((stairs_height(middle, (4.999999, 0.5)) - 0.4333).abs() < 1e-5);
	}

	#[test]
	fn a_step_on_stairs_is_three_quarters_unless_it_is_a_crawl() {
		let slowed = slowed_on_stairs((0.0, -0.0364));
		assert!((slowed.1 + 0.0273).abs() < 1e-12 && slowed.0 == 0.0);
		assert_eq!(slowed_on_stairs((0.005, -0.008)), (0.005, -0.008));
		assert!((slowed_on_stairs((0.02, 0.0)).0 - 0.015).abs() < 1e-12);
	}
}
