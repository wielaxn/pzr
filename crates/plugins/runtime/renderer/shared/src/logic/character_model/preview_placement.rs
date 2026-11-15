//! Where a preview's character stands in the preview's picture: the map from a point of the body to a pixel and a depth key, for an upright
//! view from the front (no tile projection, no tilt), as the creation screens' avatar shows it (spec/ui/drawing.md D38).

use crate::frame::KEY_RANGE;
use crate::types::preview_scene::PreviewFraming;

/// The height of the view at zoom 0, in view units; the view is a unit shorter for each unit of zoom less, and 3 units shorter when the panel is isometric
/// (spec/ui/drawing.md D38: 25 minus the panel's zoom, 22 in isometric mode).
const VIEW_UNITS: f32 = 25.0;
const ISOMETRIC_VIEW_UNITS: f32 = 22.0;
/// The height of the body mesh (one mesh unit), in view units.
// fitted: the stock's creation screen (`create_male.png`, view 28: the body fills 472 of the panel's 593 pixels) and the character window (`wearui` tab 1, view 25: 227 of 258 pixels with a cap); both give 22.3
const BODY_HEIGHT_VIEW_UNITS: f32 = 22.3;
/// How far below the middle of the view the feet stand, in view units, with no offset from the Lua.
// fitted: the creation screen puts the feet 11.4 below the middle, the character window 11.2; the stock's own lowering of the model when the Lua sets no offset is not seen in them
const FEET_BELOW_MIDDLE_VIEW_UNITS: f32 = 11.3;
/// One unit of the Lua's vertical offset, in view units: negative offsets move the character down (the creation screen's hair box sets zoom 14 and offset -0.85 to
/// show the head).
// fitted: the stock's picture with the hair box open (run `createpickers`: zoom 14, offset -0.85): the head and shoulders fill the view; the horizontal offset is taken in the same unit
const Y_OFFSET_VIEW_UNITS: f32 = 8.9;
/// A body unit of depth, in depth keys: far more than the body's thickness, far less than the key range.
const KEYS_PER_UNIT: f32 = 100.0;

// pzr:dev D632 the character is framed by the stock's view size (25 minus the zoom) with a body height, a feet place and an offset unit fitted on pictures of the stock, and the lowering of the model when the Lua sets no vertical offset is not applied
/// The picture's size in pixels and the framing, as the three rows of the map from a posed body point `(x, y, z, 1)` to pixel x, pixel y and the depth
/// key (a nearer point has a larger key).
pub fn preview_rows(
	size: (u32, u32),
	framing: &PreviewFraming,
	angle: f32,
) -> [[f32; 4]; 3] {
	let (width, height) = (size.0 as f32, size.1 as f32);
	let view_units = if framing.isometric {
		ISOMETRIC_VIEW_UNITS
	} else {
		VIEW_UNITS
	} - framing.zoom;
	let pixels_per_view_unit = height / view_units;
	let pixels_per_unit = pixels_per_view_unit * BODY_HEIGHT_VIEW_UNITS;
	let feet_x = width * 0.5 + framing.x_offset * Y_OFFSET_VIEW_UNITS * pixels_per_view_unit;
	let feet_y = height * 0.5
		+ (FEET_BELOW_MIDDLE_VIEW_UNITS - framing.y_offset.unwrap_or(0.0) * Y_OFFSET_VIEW_UNITS)
			* pixels_per_view_unit;
	let (sin, cos) = angle.sin_cos();
	[
		[pixels_per_unit * sin, 0.0, -pixels_per_unit * cos, feet_x],
		[0.0, -pixels_per_unit, 0.0, feet_y],
		[-KEYS_PER_UNIT * cos, 0.0, -KEYS_PER_UNIT * sin, KEY_RANGE * 0.5],
	]
}

#[cfg(test)]
mod tests {
	use super::*;

	fn project(
		rows: &[[f32; 4]; 3],
		point: [f32; 3],
	) -> (f32, f32, f32) {
		let apply =
			|row: &[f32; 4]| row[0] * point[0] + row[1] * point[1] + row[2] * point[2] + row[3];
		(apply(&rows[0]), apply(&rows[1]), apply(&rows[2]))
	}

	const SOUTH: f32 = std::f32::consts::FRAC_PI_2;

	/// Facing south (the viewer), the character's left (mesh +x) is on the right of the picture and its front (mesh -z) is the nearer side.
	#[test]
	fn a_character_facing_south_shows_its_front_to_the_viewer() {
		let rows = preview_rows((300, 600), &PreviewFraming::default(), SOUTH);
		let (feet_x, feet_y, key) = project(&rows, [0.0; 3]);
		let (left_x, _, _) = project(&rows, [0.1, 0.0, 0.0]);
		let (_, head_y, _) = project(&rows, [0.0, 1.0, 0.0]);
		let (_, _, front_key) = project(&rows, [0.0, 0.0, -0.1]);
		assert!(left_x > feet_x);
		assert!(head_y < feet_y);
		assert!(front_key > key);
	}

	/// A turn of a half circle swaps what is near and what is far.
	#[test]
	fn facing_north_shows_the_back() {
		let rows = preview_rows((300, 600), &PreviewFraming::default(), -SOUTH);
		let (_, _, key) = project(&rows, [0.0; 3]);
		let (_, _, front_key) = project(&rows, [0.0, 0.0, -0.1]);
		assert!(front_key < key);
	}

	/// A panel with less zoom shows the same body larger, by the ratio of the view sizes (25 minus the zoom), and the feet stay at the same place of the view.
	#[test]
	fn the_zoom_shrinks_the_view_and_so_enlarges_the_body() {
		let height_of = |zoom: f32| {
			let framing = PreviewFraming {
				zoom,
				..PreviewFraming::default()
			};
			let rows = preview_rows((300, 600), &framing, SOUTH);
			let (_, feet, _) = project(&rows, [0.0; 3]);
			let (_, head, _) = project(&rows, [0.0, 1.0, 0.0]);
			feet - head
		};
		let ratio = height_of(0.0) / height_of(-3.0);
		assert!((ratio - 28.0 / 25.0).abs() < 1e-3, "{ratio}");
	}

	/// The hair box's framing (zoom 14, offset -0.85) shows the head: the middle of the view is at the height of the face, not the chest.
	#[test]
	fn the_hair_boxes_framing_puts_the_face_in_the_middle_of_the_view() {
		let framing = PreviewFraming {
			zoom: 14.0,
			y_offset: Some(-0.85),
			..PreviewFraming::default()
		};
		let rows = preview_rows((300, 600), &framing, SOUTH);
		let (_, face, _) = project(&rows, [0.0, 0.85, 0.0]);
		assert!((face - 300.0).abs() < 40.0, "the face at {face} of 600");
	}

	#[test]
	fn the_body_stays_inside_the_key_range_at_every_turn() {
		for step in 0..8 {
			let rows = preview_rows((300, 600), &PreviewFraming::default(), step as f32 * 0.785);
			for z in [-0.6_f32, 0.6] {
				let (_, _, key) = project(&rows, [0.5, 0.5, z]);
				assert!((0.0..KEY_RANGE).contains(&key), "{key}");
			}
		}
	}
}
