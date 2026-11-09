//! The facing mark: a dark dot on the side of the body the character faces.
//!
//! The body is a capsule seen from the stock camera (tilted 30 degrees, turned 135 degrees, `models-scene.md` MS3), so a direction on the
//! ground (east is +x, south is +y) lands on the screen as `(dx - dy, (dx + dy) / 2)`: east points right and down, south left and
//! down, north right and up, west left and up. A character that faces the viewer shows the mark on the near side of the body, one that
//! faces away has it on the far side, drawn as a ring so the two read differently.

use crate::scene::Facing;

use super::shape::{BODY_TOP_ABOVE_FEET, BODY_WIDTH_PIXELS};

/// Rows above the feet row at which the mark sits: the head.
pub const MARK_HEIGHT_ABOVE_FEET: u32 = 92;
/// Radius of the mark in pixels.
pub const MARK_RADIUS_PIXELS: f32 = 6.0;
/// How far the mark's centre moves from the body's axis toward the facing, in pixels (the body's half width less the mark's radius).
const MARK_ORBIT_PIXELS: f32 = BODY_WIDTH_PIXELS as f32 / 2.0 - MARK_RADIUS_PIXELS - 2.0;
/// The ground plane is squashed by the camera's tilt: a sideways step toward the viewer moves the mark down by this share of its orbit.
const TILT_SQUASH: f32 = 0.5;
/// Width of the ring that marks "faces away", in pixels.
const RING_WIDTH_PIXELS: f32 = 2.0;

/// Where the mark sits on the body picture and how it is drawn.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FacingMark {
	/// Centre, in pixels from the picture's top-left corner.
	pub centre: (f32, f32),
	/// Drawn as a ring because the character faces away from the viewer.
	pub on_far_side: bool,
}

/// The mark for a facing.
pub fn facing_mark(facing: Facing) -> FacingMark {
	let (dx, dy) = facing.direction();
	let across = ((dx - dy) / std::f64::consts::SQRT_2) as f32;
	let toward_viewer = ((dx + dy) / std::f64::consts::SQRT_2) as f32;
	let axis_column = BODY_WIDTH_PIXELS as f32 / 2.0;
	let head_row = (BODY_TOP_ABOVE_FEET - MARK_HEIGHT_ABOVE_FEET) as f32;
	FacingMark {
		centre: (
			axis_column + MARK_ORBIT_PIXELS * across,
			head_row + MARK_ORBIT_PIXELS * TILT_SQUASH * toward_viewer,
		),
		on_far_side: toward_viewer < -f32::EPSILON,
	}
}

impl FacingMark {
	/// How much of the pixel at (`column`, `row`) the mark covers, 0 to 1.
	pub fn coverage(
		&self,
		column: u32,
		row: u32,
	) -> f32 {
		let distance = ((column as f32 + 0.5 - self.centre.0).powi(2)
			+ (row as f32 + 0.5 - self.centre.1).powi(2))
		.sqrt();
		let inside_outer = (MARK_RADIUS_PIXELS - distance + 0.5).clamp(0.0, 1.0);
		if !self.on_far_side {
			return inside_outer;
		}
		let inside_hole = (MARK_RADIUS_PIXELS - RING_WIDTH_PIXELS - distance + 0.5).clamp(0.0, 1.0);
		inside_outer * (1.0 - inside_hole)
	}
}

/// The row of the picture that is `rows` above the feet row, for the tests.
#[cfg(test)]
fn row_at(rows: u32) -> u32 {
	BODY_TOP_ABOVE_FEET - rows
}

#[cfg(test)]
mod tests {
	use super::super::shape::rows_above_feet;
	use super::*;

	const ALL: [Facing; 8] = [
		Facing::North,
		Facing::NorthEast,
		Facing::East,
		Facing::SouthEast,
		Facing::South,
		Facing::SouthWest,
		Facing::West,
		Facing::NorthWest,
	];

	fn centre(facing: Facing) -> (f32, f32) {
		facing_mark(facing).centre
	}

	#[test]
	fn the_mark_moves_the_way_the_ground_direction_lands_on_the_screen() {
		let axis = BODY_WIDTH_PIXELS as f32 / 2.0;
		assert!(
			centre(Facing::East).0 > axis && centre(Facing::East).1 > centre(Facing::NorthEast).1
		);
		assert!(centre(Facing::South).0 < axis && centre(Facing::South).1 > centre(Facing::West).1);
		assert!(centre(Facing::North).0 > axis && centre(Facing::North).1 < centre(Facing::East).1);
		assert!(centre(Facing::West).0 < axis && centre(Facing::West).1 < centre(Facing::South).1);
		assert!((centre(Facing::NorthEast).0 - axis - MARK_ORBIT_PIXELS).abs() < 1e-4);
		assert!((centre(Facing::SouthWest).0 - axis + MARK_ORBIT_PIXELS).abs() < 1e-4);
	}

	#[test]
	fn all_eight_facings_put_the_mark_in_a_different_place() {
		for (index, a) in ALL.iter().enumerate() {
			for b in &ALL[index + 1..] {
				let (pa, pb) = (centre(*a), centre(*b));
				let apart = ((pa.0 - pb.0).powi(2) + (pa.1 - pb.1).powi(2)).sqrt();
				assert!(apart > 3.0, "{a:?} and {b:?} are {apart} pixels apart");
			}
		}
	}

	#[test]
	fn the_mark_faces_the_viewer_unless_the_character_looks_up_the_screen() {
		let far: Vec<Facing> = ALL.into_iter().filter(|f| facing_mark(*f).on_far_side).collect();
		assert_eq!(far, [Facing::North, Facing::West, Facing::NorthWest]);
	}

	#[test]
	fn a_mark_that_faces_away_is_a_ring_and_the_near_one_a_solid_dot() {
		let near = facing_mark(Facing::South);
		let far = facing_mark(Facing::North);
		let at = |mark: FacingMark| (mark.centre.0 as u32, mark.centre.1 as u32);
		let (column, row) = at(near);
		assert_eq!(near.coverage(column, row), 1.0);
		let (column, row) = at(far);
		assert_eq!(far.coverage(column, row), 0.0, "a ring has a hole");
		assert!(far.coverage(column + 5, row) > 0.5, "and a rim");
	}

	#[test]
	fn the_mark_stays_inside_the_body_at_head_height() {
		for facing in ALL {
			let mark = facing_mark(facing);
			assert!(mark.centre.0 - MARK_RADIUS_PIXELS >= 0.0);
			assert!(mark.centre.0 + MARK_RADIUS_PIXELS <= BODY_WIDTH_PIXELS as f32);
			let row = row_at(MARK_HEIGHT_ABOVE_FEET);
			assert!((mark.centre.1 - row as f32).abs() <= MARK_ORBIT_PIXELS);
			assert!(rows_above_feet(row) == MARK_HEIGHT_ABOVE_FEET);
		}
	}
}
