//! Which of the game's other bodies the played character sees: a zombie on a square the player cannot see is not drawn.
//!
//! The rule is the target of the stock's fade by sight (spec `render/cutout-audit.md` CO-M1 to CO-M3, source only): a body is shown when its square is
//! can-see, or when it is could-see and within the detection range; a body within 2 squares that is shown is at full strength at once.

use pz_vision::SightField;

/// How far a creature that is could-see but outside the view cone is still noticed, in squares (CO-M1).
const DETECTION_RANGE: f64 = 3.5;

/// A square of the world: whole numbers east and south.
fn square_of(coordinate: f64) -> i32 {
	coordinate.floor() as i32
}

/// Whether a body standing at `body` (east, south, level) is shown to a viewer at `viewer` whose flags are `field`.
///
/// The field covers one level; a body on another level is shown (the flags of the other levels are not worked out, `spec/render/vision.md`).
// pzr:dev D1557 a body of the game is shown at once when its square is seen and hidden at once when it is not; the stock fades it up by 0.07 and down by 0.02 an update
pub fn is_shown(
	field: &SightField,
	viewer: (f64, f64),
	body: (f64, f64, i32),
) -> bool {
	if body.2 != field.level() {
		return true;
	}
	let (x, y) = (square_of(body.0), square_of(body.1));
	if field.can_see(x, y) {
		return true;
	}
	let distance = (body.0 - viewer.0).hypot(body.1 - viewer.1);
	field.could_see(x, y) && distance < DETECTION_RANGE
}

#[cfg(test)]
mod tests {
	use pz_world::SquareArea;

	use super::*;

	fn blind_field() -> SightField {
		SightField::blind(
			SquareArea {
				low: (0, 0),
				high: (20, 20),
			},
			0,
		)
	}

	#[test]
	fn a_body_on_a_square_the_viewer_cannot_see_is_hidden() {
		let blind = blind_field();
		assert!(!is_shown(&blind, (5.5, 5.5), (12.5, 5.5, 0)));
		let mut sees_all = blind_field();
		sees_all.see_everything();
		assert!(is_shown(&sees_all, (5.5, 5.5), (12.5, 5.5, 0)));
	}

	#[test]
	fn a_body_that_is_could_see_but_not_in_view_is_shown_only_near() {
		let mut field = blind_field();
		field.set_could_see(6, 5);
		field.set_could_see(15, 5);
		assert!(is_shown(&field, (5.5, 5.5), (6.5, 5.5, 0)));
		assert!(!is_shown(&field, (5.5, 5.5), (15.5, 5.5, 0)));
	}

	#[test]
	fn a_body_on_another_level_is_shown() {
		assert!(is_shown(&blind_field(), (5.5, 5.5), (12.5, 5.5, 1)));
	}
}
