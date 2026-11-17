//! The steps a window climb makes by itself: easing to the middle of the window's square, and crossing the window's edge into the far square (spec
//! player-traversal TV11; measured on 12 stock climbs through one window: both ways, from standing and from a walk).

use pz_collision::{Axis, Side};

use crate::types::WindowSlide;

/// TV11: the climb moves the character this far a second toward the middle line of the window's square and across the edge (a thirtieth of a second
/// at 0.05 tile: measured 0.025 tile in each 60th-of-a-second update, 26 of 26 steps).
pub const SLIDE_TILES_PER_SECOND: f64 = 1.5;

/// The place the slide asks the character to move in one update, in squares east and south, and whether it replaced the clips' travel along the climb.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideStep {
	pub step: (f64, f64),
	/// The character is crossing the edge by the slide: the clips' own travel along the climb is not added in this update.
	pub replaces_clip_travel: bool,
}

/// TV11: how far the character is moved in one update by the slide, for a character at `position` climbing across `side`.
pub fn slide_step(
	side: Side,
	slide: &WindowSlide,
	position: (f64, f64),
	seconds: f64,
) -> SlideStep {
	let most = SLIDE_TILES_PER_SECOND * seconds;
	let (along, cross) = match side.axis() {
		Axis::Across => (position.0, position.1),
		Axis::Down => (position.1, position.0),
	};
	let to_middle = (slide.middle - cross).clamp(-most, most);
	let crossing = slide.crossing && along.floor() as i32 != slide.far_square;
	let along_step = if crossing {
		direction_along(side) * most
	} else {
		0.0
	};
	SlideStep {
		step: match side.axis() {
			Axis::Across => (along_step, to_middle),
			Axis::Down => (to_middle, along_step),
		},
		replaces_clip_travel: crossing,
	}
}

/// TV12: which way a climb through the window goes, and where the slide takes the character. The window is on the north edge (else the west edge) of
/// the square at `column`, `row`; the character at `at` is on one side of the edge and climbs to the other.
pub fn begin_climb(
	column: i32,
	row: i32,
	north: bool,
	at: (f64, f64),
) -> (Side, WindowSlide) {
	let (edge, standing, square, middle) = if north {
		(f64::from(row), at.1, row, f64::from(column) + MIDDLE_OF_SQUARE)
	} else {
		(f64::from(column), at.0, column, f64::from(row) + MIDDLE_OF_SQUARE)
	};
	let toward_larger = standing < edge;
	let side = match (north, toward_larger) {
		(true, true) => Side::South,
		(true, false) => Side::North,
		(false, true) => Side::East,
		(false, false) => Side::West,
	};
	let far_square = if toward_larger {
		square
	} else {
		square - 1
	};
	(
		side,
		WindowSlide {
			middle,
			far_square,
			crossing: false,
		},
	)
}

/// The middle of a square, as a fraction of it.
const MIDDLE_OF_SQUARE: f64 = 0.5;

/// 1 when the climb goes toward larger coordinates (east, south), -1 toward smaller ones.
fn direction_along(side: Side) -> f64 {
	match side {
		Side::East | Side::South => 1.0,
		Side::West | Side::North => -1.0,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const TICK: f64 = 1.0 / 60.0;

	fn slide(crossing: bool) -> WindowSlide {
		WindowSlide {
			middle: 10.5,
			far_square: 11,
			crossing,
		}
	}

	// spec: TV11: the coordinate across the climb eases to the middle line at 0.025 a update and stops on it.
	#[test]
	fn the_cross_coordinate_eases_to_the_middle_line_and_stops_on_it() {
		let first = slide_step(Side::East, &slide(false), (9.6, 10.55), TICK);
		assert!((first.step.1 + 0.025).abs() < 1e-12 && first.step.0 == 0.0);
		let near = slide_step(Side::East, &slide(false), (9.6, 10.51), TICK);
		assert!((near.step.1 + 0.01).abs() < 1e-12);
		let on = slide_step(Side::East, &slide(false), (9.6, 10.5), TICK);
		assert_eq!(on.step, (0.0, 0.0));
	}

	// spec: TV11: during the start clip the slide does not cross the edge and leaves the clips' travel alone.
	#[test]
	fn before_the_start_clip_is_over_nothing_crosses_the_edge() {
		let step = slide_step(Side::East, &slide(false), (10.2, 10.5), TICK);
		assert_eq!(step.step, (0.0, 0.0));
		assert!(!step.replaces_clip_travel);
	}

	// spec: TV11: after the start clip the character is moved 0.025 an update across the edge until it stands in the far square.
	#[test]
	fn after_the_start_clip_the_character_crosses_until_it_stands_in_the_far_square() {
		let step = slide_step(Side::East, &slide(true), (10.9, 10.5), TICK);
		assert!((step.step.0 - 0.025).abs() < 1e-12);
		assert!(step.replaces_clip_travel);
		let past = slide_step(Side::East, &slide(true), (11.0117, 10.5), TICK);
		assert_eq!(past.step, (0.0, 0.0));
		assert!(!past.replaces_clip_travel, "the clips' travel takes over");
	}

	// spec: TV12: the climb goes to the side of the edge the character is not on, into the square beyond it, and eases to the middle line of the window's square.
	#[test]
	fn a_climb_goes_across_the_edge_from_whichever_side_the_character_is_on() {
		let (side, slide) = begin_climb(10725, 10266, false, (10724.6, 10266.55));
		assert_eq!((side, slide.far_square, slide.middle), (Side::East, 10725, 10266.5));
		let (side, slide) = begin_climb(10725, 10266, false, (10725.4, 10266.5));
		assert_eq!((side, slide.far_square), (Side::West, 10724));
		let (side, slide) = begin_climb(8, 20, true, (8.5, 19.6));
		assert_eq!((side, slide.far_square, slide.middle), (Side::South, 20, 8.5));
		let (side, slide) = begin_climb(8, 20, true, (8.5, 20.4));
		assert_eq!((side, slide.far_square), (Side::North, 19));
		assert!(!slide.crossing);
	}

	// spec: TV11: the climb out toward the west or north crosses toward smaller coordinates, and a north-south climb eases the east-west coordinate.
	#[test]
	fn a_climb_toward_the_north_or_west_crosses_toward_smaller_coordinates() {
		let west = WindowSlide {
			middle: 10.5,
			far_square: 9,
			crossing: true,
		};
		let step = slide_step(Side::West, &west, (10.05, 10.49), TICK);
		assert!((step.step.0 + 0.025).abs() < 1e-12);
		assert!((step.step.1 - 0.01).abs() < 1e-12);
		let north = slide_step(Side::North, &west, (10.4, 10.05), TICK);
		assert!((north.step.1 + 0.025).abs() < 1e-12);
		assert!((north.step.0 - 0.025).abs() < 1e-12, "eased by at most the slide");
	}
}
