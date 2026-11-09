//! A number that is equal for two bodies that are drawn the same.

use std::hash::{Hash, Hasher};

use super::palette::SkinPalette;
use super::placement::BodyPlacement;

/// The signature of a body's exact place, depth, facing and pose. Two bodies with the same signature draw the same pixels, so a canvas that
/// holds one needs no redraw for the other; it is never zero (zero marks the sprites of the world).
pub fn body_signature(
	placement: &BodyPlacement,
	palette: &SkinPalette,
) -> u64 {
	let mut hasher = std::collections::hash_map::DefaultHasher::new();
	// the place in the world, not in the picture: a larger canvas and the window's picture of the same body must agree
	let world_x = placement.feet_pixel.0 as i64 + placement.origin.0;
	let world_y = placement.feet_pixel.1 as i64 + placement.origin.1;
	world_x.hash(&mut hasher);
	world_y.hash(&mut hasher);
	placement.feet_key.to_bits().hash(&mut hasher);
	placement.angle.to_bits().hash(&mut hasher);
	placement.sex.hash(&mut hasher);
	for matrix in &palette.matrices {
		for value in matrix {
			value.to_bits().hash(&mut hasher);
		}
	}
	hasher.finish().max(1)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::character_model::BodySex;

	fn placement(angle: f32) -> BodyPlacement {
		BodyPlacement {
			feet_pixel: (640.0, 416.0),
			feet_key: 300.25,
			angle,
			sex: BodySex::Male,
			origin: (0, 0),
		}
	}

	#[test]
	fn the_same_body_has_the_same_signature_and_any_change_makes_another() {
		let palette = SkinPalette::identity(4);
		let base = body_signature(&placement(0.5), &palette);
		assert_eq!(base, body_signature(&placement(0.5), &palette));
		assert_ne!(base, body_signature(&placement(0.6), &palette));
		let mut moved = placement(0.5);
		moved.feet_key += 0.01;
		assert_ne!(base, body_signature(&moved, &palette));
		// the same body in a picture that starts elsewhere in the world is the same body
		let mut shifted = placement(0.5);
		shifted.feet_pixel.0 -= 300.0;
		shifted.origin.0 += 300;
		assert_eq!(base, body_signature(&shifted, &palette));
		let mut posed = palette.clone();
		posed.matrices[2][12] = 0.1;
		assert_ne!(base, body_signature(&placement(0.5), &posed));
	}
}
