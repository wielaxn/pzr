//! Keeping the character off the lines of the walls it slides along.
//!
//! pzr:ext Q302 the player is kept at least a set distance from the line of a wall, a window or a shut door while it moves, where the original lets a character that slides along a wall come right up to it (the feeler of a step that grazes the wall reaches next to nothing)
//!
//! The rule only pushes a position that has come nearer to a blocked edge of its own square than the clearance, straight away from that
//! edge, and never out of the square. It reads the four edges of the square the position is on: an open edge (a doorway, a gap, the square
//! next to the end of a wall) pushes nothing, so no door, window or gap is closed. Where two edges of one square are both blocked (a
//! corridor, a doorway, a corner) the position is kept inside the band that is clear of both; a corridor narrower than twice the clearance
//! has its clearance cut to half its width, so it can always be walked.

use super::cells::cell_of;
use crate::types::{Cell, CollisionView};

/// The widest clearance that can be kept in a one-square corridor: half the square.
pub const WIDEST_CLEARANCE: f64 = 0.5;

/// One axis of a position within its square: the nearest it may come to the low edge and the far edge, given which of them are blocked.
fn kept_within(
	along: f64,
	low_blocked: bool,
	high_blocked: bool,
	clearance: f64,
) -> f64 {
	let low = if low_blocked {
		clearance
	} else {
		0.0
	};
	let high = if high_blocked {
		1.0 - clearance
	} else {
		1.0
	};
	along.clamp(low, high)
}

/// The position moved off the blocked edges of its square so that it is at least `clearance` from each (at most half a square).
/// A clearance of nothing, or less, leaves the position as it is.
pub fn keep_clear_of_walls(
	view: &dyn CollisionView,
	position: (f64, f64),
	clearance: f64,
) -> (f64, f64) {
	if clearance <= 0.0 {
		return position;
	}
	let clearance = clearance.min(WIDEST_CLEARANCE);
	let cell = cell_of(position);
	let blocked = |to: Cell| view.edge_blocker(cell, to).is_some();
	let (west, east) = (blocked((cell.0 - 1, cell.1)), blocked((cell.0 + 1, cell.1)));
	let (north, south) = (blocked((cell.0, cell.1 - 1)), blocked((cell.0, cell.1 + 1)));
	let within_x = kept_within(position.0 - f64::from(cell.0), west, east, clearance);
	let within_y = kept_within(position.1 - f64::from(cell.1), north, south, clearance);
	(f64::from(cell.0) + within_x, f64::from(cell.1) + within_y)
}

#[cfg(test)]
mod tests {
	use super::super::step::resolve_step;
	use super::super::test_grid::Grid;
	use super::*;
	use crate::types::Axis;

	const CLEARANCE: f64 = 0.3;

	#[test]
	fn no_clearance_changes_nothing() {
		let view = Grid::default().west_face(10, 0, 5);
		assert_eq!(keep_clear_of_walls(&view, (9.99, 2.5), 0.0), (9.99, 2.5));
	}

	#[test]
	fn a_position_near_a_wall_is_pushed_straight_off_it_and_one_far_enough_is_left() {
		let view = Grid::default().west_face(10, 0, 5);
		let pushed = keep_clear_of_walls(&view, (9.95, 2.5), CLEARANCE);
		assert!((pushed.0 - 9.7).abs() < 1e-12 && pushed.1 == 2.5, "{pushed:?}");
		assert_eq!(keep_clear_of_walls(&view, (9.6, 2.5), CLEARANCE), (9.6, 2.5));
	}

	/// The wall on the far side of the square pushes from that side (the east face of column 10 is the west face of column 11).
	#[test]
	fn each_side_of_the_square_pushes_from_its_own_edge() {
		let view = Grid::default().west_face(10, 0, 5);
		let pushed = keep_clear_of_walls(&view, (10.05, 2.5), CLEARANCE);
		assert!((pushed.0 - 10.3).abs() < 1e-12, "{pushed:?}");
	}

	/// An edge that is open pushes nothing: the doorway of a wall, the square beside the end of a wall.
	#[test]
	fn an_open_edge_is_not_a_wall() {
		let view = Grid::default().west_face(10, 0, 1).west_face(10, 3, 5);
		assert_eq!(
			keep_clear_of_walls(&view, (9.99, 2.5), CLEARANCE),
			(9.99, 2.5),
			"the gap at row 2"
		);
	}

	/// A doorway one square wide between two walls stays walkable: the band that is clear of both is the middle of the square.
	#[test]
	fn a_doorway_and_a_corridor_keep_a_band_to_walk_in() {
		let view = Grid::default().west_face(10, 0, 5).west_face(11, 0, 5);
		for start in [10.05, 10.5, 10.95] {
			let at = keep_clear_of_walls(&view, (start, 2.5), CLEARANCE);
			assert!((10.3..=10.7).contains(&at.0), "{start}: {at:?}");
		}
		let at = keep_clear_of_walls(&view, (10.01, 2.5), 0.9);
		assert!((at.0 - 10.5).abs() < 1e-12, "a clearance larger than half is cut to half: {at:?}");
	}

	/// A corner keeps clear of both walls.
	#[test]
	fn a_corner_keeps_clear_of_both_walls() {
		let view = Grid::default()
			.west_face(10, 0, 5)
			.wall_between((9, 5), (9, 6))
			.wall_between((8, 5), (8, 6));
		let at = keep_clear_of_walls(&view, (9.98, 5.98), CLEARANCE);
		assert!((at.0 - 9.7).abs() < 1e-12 && (at.1 - 5.7).abs() < 1e-12, "{at:?}");
	}

	/// Sliding along a wall at 45 degrees with the clearance keeps the player the clearance away from the wall and still slides.
	#[test]
	fn a_slide_along_a_wall_keeps_the_clearance_and_keeps_moving() {
		let view = Grid::default().west_face(10, -80, 80);
		let slant = std::f64::consts::FRAC_1_SQRT_2;
		let mut position = (6.5, 2.5);
		let mut least = f64::MAX;
		let mut favoured = Axis::Across;
		for _ in 0..300 {
			let step = (0.036 * slant, 0.036 * slant);
			position = resolve_step(&view, position, step, favoured).position;
			position = keep_clear_of_walls(&view, position, CLEARANCE);
			favoured = favoured.other();
			least = least.min(10.0 - position.0);
		}
		assert!(least >= CLEARANCE - 1e-9, "{least}");
		assert!(position.1 > 8.0, "it slid along the wall: {position:?}");
	}

	/// The grazing approach that gets within 0.02 of the wall without the clearance (pressed in, then the body turns along the wall).
	#[test]
	fn a_grazing_slide_stays_off_the_wall() {
		let view = Grid::default().west_face(10, -80, 80);
		let mut position = (9.5, 2.5);
		let mut least = f64::MAX;
		for update in 0..120 {
			// the step direction turns from straight at the wall to along it by 3 degrees an update
			let angle = (update as f64 * 3.0).min(90.0).to_radians();
			let step = (0.07 * angle.cos(), 0.07 * angle.sin());
			position = resolve_step(&view, position, step, Axis::Across).position;
			least = least.min(10.0 - position.0);
		}
		assert!(least < 0.1, "without the clearance the slide ends at the wall: {least}");
		let mut position = (9.5, 2.5);
		let mut least = f64::MAX;
		for update in 0..120 {
			let angle = (update as f64 * 3.0).min(90.0).to_radians();
			let step = (0.07 * angle.cos(), 0.07 * angle.sin());
			position = resolve_step(&view, position, step, Axis::Across).position;
			position = keep_clear_of_walls(&view, position, CLEARANCE);
			least = least.min(10.0 - position.0);
		}
		assert!(least >= CLEARANCE - 1e-9, "{least}");
	}
}
