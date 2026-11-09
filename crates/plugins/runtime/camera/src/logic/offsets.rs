//! Where the picture's top left corner lies in the world's screen space: the camera follows the player's exact place (spec
//! `camera.follow.offsets.001`, `camera.follow.level.001`, `camera.follow.chroffset.001`, rules F1, F4 to F6 of `spec/render/camera.md`).
//!
//! Everything is worked out in 32-bit floats in the order the rule is written: the game keeps places and offsets as 32-bit floats and an
//! exact match with the stock numbers needs the same rounding (the follow legs of the oracle suite match in every frame).

pub use crate::types::followed_place::FollowedPlace;
pub use crate::types::shown_offsets::ShownOffsets;

/// F1: tile width over two, the screen step of one tile east (and the same step west) in units.
const HALF_TILE_WIDTH_UNITS: f32 = 64.0;
/// F1: tile height over two, the screen step of one tile south in units.
const HALF_TILE_HEIGHT_UNITS: f32 = 32.0;
/// F1: one level lifts a point by this many units.
const LEVEL_HEIGHT_UNITS: f32 = 192.0;
/// F6: the vertical camera constant, the feet sit this far below the picture's centre (the horizontal constant is 0).
pub const PLAYER_OFFSET_Y_UNITS: f32 = -56.0;
/// F5: the character's render offset moves the camera by this many units per unit of the offset (the stock never sets it).
const RENDER_OFFSET_FACTOR: f32 = 1.5;
/// F4: while climbing a rope or a ladder the camera is this many levels above the character.
pub const CLIMBING_LEVEL_RAISE: f32 = 0.6;

/// F4: the level the camera looks from. A character climbing a rope or a ladder is followed from 0.6 of a level higher, switched at
/// once at the start and the end of the climb; in a vehicle it is the vehicle body's height in levels, not the character's.
pub fn camera_level(
	place: FollowedPlace,
	climbing: bool,
	vehicle_body_level: Option<f32>,
) -> f32 {
	if let Some(body_level) = vehicle_body_level {
		return body_level;
	}
	if climbing {
		place.z + CLIMBING_LEVEL_RAISE
	} else {
		place.z
	}
}

/// The level the cut-away logic treats as the player's: the whole level the camera is on.
pub fn cutaway_level(camera_level: f32) -> i32 {
	camera_level.floor() as i32
}

/// F1: the offsets that centre the picture of `offscreen` world units on the followed place, before the pan.
pub fn centred_offsets(
	place: FollowedPlace,
	camera_level: f32,
	render_offset: f32,
	offscreen: (i32, i32),
) -> (f32, f32) {
	let half_width = offscreen.0 as f32 / 2.0;
	let half_height = offscreen.1 as f32 / 2.0;
	let across = HALF_TILE_WIDTH_UNITS * (place.x - place.y) - half_width;
	let down = HALF_TILE_HEIGHT_UNITS * (place.x + place.y)
		- LEVEL_HEIGHT_UNITS * camera_level
		- half_height
		- RENDER_OFFSET_FACTOR * render_offset
		+ PLAYER_OFFSET_Y_UNITS;
	(across, down)
}

/// P2: the offsets every consumer gets, the centred offsets plus the pan, cut toward zero.
pub fn shown_offsets(
	centred: (f32, f32),
	pan: (i32, i32),
) -> ShownOffsets {
	((centred.0 + pan.0 as f32) as i32, (centred.1 + pan.1 as f32) as i32)
}

/// The world place whose followed offsets are `shown`, for a renderer that is asked where the camera looks: the followed place moved by
/// the pan, a screen step turned back into the world's axes.
pub fn view_centre_in_squares(
	place: (f64, f64),
	pan: (i32, i32),
) -> (f64, f64) {
	const TILE_WIDTH_UNITS: f64 = 128.0;
	const TILE_HEIGHT_UNITS: f64 = 64.0;
	let across = f64::from(pan.0) / TILE_WIDTH_UNITS;
	let down = f64::from(pan.1) / TILE_HEIGHT_UNITS;
	(place.0 + across + down, place.1 + down - across)
}

/// The offsets a renderer cuts from a view centre, as `pz_render_shared::projection::Camera::following` does: in double precision, with
/// the window times the zoom exactly (not cut to a whole picture size).
fn offsets_cut_by_the_renderer(
	centre: (f64, f64),
	level: f64,
	window: (i32, i32),
	zoom: f64,
) -> (f64, f64) {
	const FEET_BELOW_CENTRE_UNITS: f64 = 56.0;
	let across = 64.0 * (centre.0 - centre.1);
	let down = 32.0 * (centre.0 + centre.1) - 192.0 * level;
	(
		(across - f64::from(window.0) * zoom / 2.0).trunc(),
		(down - f64::from(window.1) * zoom / 2.0 - FEET_BELOW_CENTRE_UNITS).trunc(),
	)
}

/// The view centre moved by at most a unit and a half on the screen, and only when it has to be, so that the renderer's own cut of the
/// offsets (in double precision) gives exactly the offsets the camera published (in single precision). Otherwise the picture would be
/// drawn one unit off the published numbers in a few frames in a hundred.
pub fn snap_view_centre_to_offsets(
	centre: (f64, f64),
	level: f64,
	window: (i32, i32),
	zoom: f64,
	published: ShownOffsets,
) -> (f64, f64) {
	let drawn = offsets_cut_by_the_renderer(centre, level, window, zoom);
	let wanted = (f64::from(published.0), f64::from(published.1));
	if drawn == wanted {
		return centre;
	}
	// A value cut toward zero to `p` lies half a unit past it, away from zero (and at 0.5 for 0).
	let middle = |p: f64| {
		if p < 0.0 {
			p - 0.5
		} else {
			p + 0.5
		}
	};
	let across = middle(wanted.0) + f64::from(window.0) * zoom / 2.0;
	let down = middle(wanted.1) + f64::from(window.1) * zoom / 2.0 + 56.0 + 192.0 * level;
	let (sum, difference) = (down / 32.0, across / 64.0);
	((sum + difference) / 2.0, (sum - difference) / 2.0)
}

#[cfg(test)]
mod tests {
	use super::*;

	const WINDOW_PICTURE: (i32, i32) = (1280, 720);

	fn at(
		x: f32,
		y: f32,
		z: f32,
	) -> FollowedPlace {
		FollowedPlace {
			x,
			y,
			z,
		}
	}

	fn shown(
		place: FollowedPlace,
		picture: (i32, i32),
	) -> ShownOffsets {
		shown_offsets(centred_offsets(place, place.z, 0.0, picture), (0, 0))
	}

	/// Oracle `f_walk_e` first row: the player at (10628.5, 9278.5) on level 0 read offsets 85760 and 636608.
	#[test]
	fn the_offsets_of_a_stock_row() {
		assert_eq!(shown(at(10628.5, 9278.5, 0.0), WINDOW_PICTURE), (85760, 636608));
	}

	/// Oracle `f_run_n`: a position between squares gives the truncated offsets.
	#[test]
	fn a_moving_player_is_followed_by_the_formula_to_the_unit() {
		let (x, y) = (10690.5_f32, 9274.716_f32);
		let (across, down) = centred_offsets(at(x, y, 0.0), 0.0, 0.0, WINDOW_PICTURE);
		assert_eq!(across as i32, (64.0 * (f64::from(x) - f64::from(y)) - 640.0) as i32);
		assert!(
			(f64::from(down) - (32.0 * (f64::from(x) + f64::from(y)) - 360.0 - 56.0)).abs() < 1.0
		);
	}

	/// Oracle `m_offsety10` and `m_offsety_m20`: a render offset of 10 moves the vertical offset by -15, of -20 by +30.
	#[test]
	fn the_render_offset_moves_the_camera_by_one_and_a_half_times() {
		let place = at(10628.5, 9278.5, 0.0);
		let base = centred_offsets(place, 0.0, 0.0, WINDOW_PICTURE);
		let raised = centred_offsets(place, 0.0, 10.0, WINDOW_PICTURE);
		let lowered = centred_offsets(place, 0.0, -20.0, WINDOW_PICTURE);
		assert_eq!(raised.0, base.0);
		assert_eq!(raised.1 - base.1, -15.0);
		assert_eq!(lowered.1 - base.1, 30.0);
	}

	/// Oracle `m_headz`: the climbing flag put the offset 116 units up (115.2 cut toward zero).
	#[test]
	fn a_climbing_character_is_followed_from_six_tenths_of_a_level_higher() {
		let place = at(10628.5, 9278.5, 0.0);
		let level = camera_level(place, true, None);
		assert_eq!(level, 0.6);
		let (_, down) = centred_offsets(place, level, 0.0, WINDOW_PICTURE);
		assert_eq!(down as i32, 636608 - 116);
		assert_eq!(camera_level(place, false, None), 0.0);
	}

	/// Oracle `d_enter_idle`: a car at rest raised the camera by 0.109 to 0.115 of a level (21 to 22 units).
	#[test]
	fn in_a_vehicle_the_camera_level_is_the_vehicle_bodys() {
		let place = at(10628.5, 9278.5, 0.0);
		assert_eq!(camera_level(place, true, Some(0.109)), 0.109);
		let (_, down) = centred_offsets(place, 0.109, 0.0, WINDOW_PICTURE);
		assert_eq!(down as i32, 636608 - 21);
	}

	#[test]
	fn the_cutaway_level_is_the_whole_level_of_the_camera() {
		assert_eq!(cutaway_level(0.6), 0);
		assert_eq!(cutaway_level(1.4), 1);
		assert_eq!(cutaway_level(-0.2), -1);
	}

	/// P2: the shown offsets are the integer part toward zero of the offsets plus the pan.
	#[test]
	fn the_pan_is_added_before_the_offsets_are_cut_toward_zero() {
		assert_eq!(shown_offsets((100.9, -100.9), (0, 0)), (100, -100));
		assert_eq!(shown_offsets((100.9, -100.9), (1, -1)), (101, -101));
		assert_eq!(shown_offsets((-0.5, 0.5), (0, 0)), (0, 0));
	}

	/// A centre the renderer would cut one unit off the published offsets is moved so that it cuts them exactly, and one that already does
	/// is left alone.
	#[test]
	fn the_view_centre_is_snapped_only_when_the_renderers_cut_differs() {
		let window = (1280, 720);
		let centre = (10690.5003, 9377.5);
		let drawn = offsets_cut_by_the_renderer(centre, 0.0, window, 1.0);
		let published = (drawn.0 as i32, drawn.1 as i32);
		assert_eq!(snap_view_centre_to_offsets(centre, 0.0, window, 1.0, published), centre);
		for off in [(1, 0), (0, -1), (-1, 1)] {
			let wrong = (published.0 + off.0, published.1 + off.1);
			let snapped = snap_view_centre_to_offsets(centre, 0.0, window, 1.0, wrong);
			let cut = offsets_cut_by_the_renderer(snapped, 0.0, window, 1.0);
			assert_eq!((cut.0 as i32, cut.1 as i32), wrong);
			assert!((snapped.0 - centre.0).abs() < 0.03 && (snapped.1 - centre.1).abs() < 0.03);
		}
		let negative = snap_view_centre_to_offsets((-100.0, 50.0), 1.0, window, 2.0, (-7, -3));
		let cut = offsets_cut_by_the_renderer(negative, 1.0, window, 2.0);
		assert_eq!((cut.0 as i32, cut.1 as i32), (-7, -3));
	}

	/// Oracle `s_stairs`: the camera follows the continuous height on stairs.
	#[test]
	fn the_camera_follows_the_continuous_height_on_stairs() {
		let low = shown(at(10628.5, 9278.5, 0.0), WINDOW_PICTURE);
		let high = shown(at(10628.5, 9278.5, 0.5), WINDOW_PICTURE);
		assert_eq!(low.1 - high.1, 96);
	}

	/// The view centre moved by the pan puts the same followed place plus the pan on the screen.
	#[test]
	fn the_view_centre_shifts_by_the_pan_in_screen_units() {
		let place = (100.0, 100.0);
		let (x, y) = view_centre_in_squares(place, (128, 0));
		assert!(
			(x - 101.0).abs() < 1e-9 && (y - 99.0).abs() < 1e-9,
			"right on screen is east and north"
		);
		assert_eq!(view_centre_in_squares(place, (0, 0)), (100.0, 100.0));
	}
}
