//! The colours of a corner wall piece (`spec/render/lighting-draw.md` LD2 as corrected by the corner rule, ledger `render.lighting.draw.007`).
//!
//! A piece that holds both walls is drawn as two halves that meet at the north-west corner of its square: the left half is the west wall (its
//! bottom runs from the south-west floor vertex to the north-west one, its top between the matching upper vertices) and the right half the north
//! wall (north-west floor vertex to north-east). Both halves share the colours at the north-west corner, so the piece shades to the lower of the
//! two ends of the corner instead of across its whole width. No corner is nudged: the 4.5 percent nudge belongs to the single-wall pieces.
//! Origin: ported.

use crate::logic::light::Light;

/// The six colours of a corner piece: the left and right ends of its picture, and the north-west corner where the two halves meet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CornerPieceLight {
	pub left_top: Light,
	pub left_bottom: Light,
	pub apex_top: Light,
	pub apex_bottom: Light,
	pub right_top: Light,
	pub right_bottom: Light,
}

/// The colours of a corner piece from the square's four floor vertices and four upper vertices (north-west, north-east, south-east, south-west).
pub fn corner_piece_light(
	floor: [Light; 4],
	upper: [Light; 4],
) -> CornerPieceLight {
	CornerPieceLight {
		left_top: upper[3],
		left_bottom: floor[3],
		apex_top: upper[0],
		apex_bottom: floor[0],
		right_top: upper[1],
		right_bottom: floor[1],
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_corner_piece_meets_at_the_north_west_corner_with_no_nudge() {
		let floor = [Light::grey(10), Light::grey(20), Light::grey(30), Light::grey(40)];
		let upper = [Light::grey(50), Light::grey(60), Light::grey(70), Light::grey(80)];
		let piece = corner_piece_light(floor, upper);
		assert_eq!((piece.left_bottom, piece.left_top), (Light::grey(40), Light::grey(80)));
		assert_eq!((piece.apex_bottom, piece.apex_top), (Light::grey(10), Light::grey(50)));
		assert_eq!((piece.right_bottom, piece.right_top), (Light::grey(20), Light::grey(60)));
	}
}
