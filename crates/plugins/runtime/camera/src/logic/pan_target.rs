//! Where the mouse asks the pan to go (spec `camera.pan.aim.001`, `camera.pan.key.001`, rules P3 and P4 of `spec/render/camera.md`).
//!
//! The mouse position is measured from the centre of the player's viewport. The shorter side of the viewport decides how far the mouse
//! may travel, and only one axis is scaled to make the reach round (the dead zone is an ellipse in window pixels).

use crate::logic::view_geometry::Viewport;

/// P3: the aim pan reaches this many times the mouse's distance past the dead zone.
const AIM_PAN_REACH: f32 = 7.0;
/// P4: the pan key reaches this many times the mouse's distance from the centre.
const KEY_PAN_REACH: f32 = 2.0;
/// P3: the reference width of the pan maths, whatever the window: the largest aim pan is about `7 * 1366 / 6` for any resolution.
const REFERENCE_WIDTH: f32 = 1366.0;

/// The mouse offset from the viewport's centre in the scaled axes, and the ratio that undoes the scaling and the reference width.
struct MouseOffset {
	dx: f32,
	dy: f32,
	ratio: f32,
}

fn mouse_offset(
	mouse: (f32, f32),
	viewport: Viewport,
) -> MouseOffset {
	let (width, height) = (viewport.width as f32, viewport.height as f32);
	let mut dx = mouse.0 - width / 2.0;
	let mut dy = mouse.1 - height / 2.0;
	let mut ratio;
	if width > height {
		ratio = height / width;
		dx *= ratio;
	} else {
		ratio = width / height;
		dy *= ratio;
	}
	ratio = ratio * width / REFERENCE_WIDTH;
	MouseOffset {
		dx,
		dy,
		ratio,
	}
}

fn shorter_side(viewport: Viewport) -> f32 {
	viewport.width.min(viewport.height) as f32
}

/// P3: the pan the aim input asks for with the mouse at `mouse` (window pixels): nothing inside the dead zone (the shorter side over
/// 2 less over 6 from the centre), beyond it seven times the distance past the zone, which grows until the shorter side over 2.
pub fn aim_pan_target(
	mouse: (f32, f32),
	viewport: Viewport,
) -> (f32, f32) {
	let MouseOffset {
		dx,
		dy,
		ratio,
	} = mouse_offset(mouse, viewport);
	let side = shorter_side(viewport);
	let dead_zone = side / 2.0 - side / 6.0;
	let length = dx.hypot(dy);
	if length < dead_zone {
		return (0.0, 0.0);
	}
	let scale = (length.min(side / 2.0) - dead_zone) / length;
	(AIM_PAN_REACH * dx * scale / ratio, AIM_PAN_REACH * dy * scale / ratio)
}

/// P4: the pan the pan key asks for: twice the mouse's distance from the centre, the distance held to the shorter side over 2.
pub fn pan_key_target(
	mouse: (f32, f32),
	viewport: Viewport,
) -> (f32, f32) {
	let MouseOffset {
		mut dx,
		mut dy,
		ratio,
	} = mouse_offset(mouse, viewport);
	let limit = shorter_side(viewport) / 2.0;
	let length = dx.hypot(dy);
	if length > limit {
		dx = dx * limit / length;
		dy = dy * limit / length;
	}
	(KEY_PAN_REACH * dx / ratio, KEY_PAN_REACH * dy / ratio)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::logic::view_geometry::player_viewport;

	fn window() -> Viewport {
		player_viewport(0, 1, (1280, 720))
	}

	fn near(
		actual: (f32, f32),
		expected: (f32, f32),
	) {
		assert!(
			(actual.0 - expected.0).abs() < 0.1 && (actual.1 - expected.1).abs() < 0.1,
			"{actual:?} against {expected:?}"
		);
	}

	/// Oracle `check_pan.py` P3 lines: the targets of the aim pan at 1280 by 720.
	#[test]
	fn the_aim_targets_of_the_oracle_runs() {
		near(aim_pan_target((1240.0, 359.0), window()), (1294.9, -3.8));
		near(aim_pan_target((640.0, 19.0), window()), (0.0, -1341.3));
		near(aim_pan_target((1000.0, 599.0), window()), (628.9, 742.2));
		near(aim_pan_target((100.0, 59.0), window()), (-1132.0, -1121.8));
	}

	/// Oracle: mouse positions inside the dead zone (up to 400 pixels from the centre on a 1280 wide window) gave a pan of 0.
	#[test]
	fn inside_the_dead_zone_the_aim_target_is_zero() {
		for x in [640.0, 740.0, 890.0, 1040.0] {
			assert_eq!(aim_pan_target((x, 359.0), window()), (0.0, 0.0), "mouse at {x}");
		}
		assert_eq!(aim_pan_target((640.0, 159.0), window()), (0.0, 0.0));
	}

	/// Spec P3: the largest target is `7 * 1366 / 6`, about 1594, at any resolution.
	#[test]
	fn the_largest_aim_target_is_the_same_at_every_resolution() {
		for size in [(1280, 720), (1920, 1080), (2560, 1440)] {
			let viewport = player_viewport(0, 1, size);
			let far = aim_pan_target((size.0 as f32, size.1 as f32 / 2.0), viewport);
			assert!((far.0 - 7.0 * 1366.0 / 6.0).abs() < 1.0, "{size:?}: {far:?}");
		}
	}

	/// Oracle `pa_pankey_run`: the pan key with the mouse at (1100, 499) on 1280 by 720 has the target (981.8, 527.4).
	#[test]
	fn the_pan_key_target_of_the_oracle_run() {
		near(pan_key_target((1100.0, 499.0), window()), (981.8, 527.4));
	}

	/// Oracle `pa_both`: with the mouse at (1240, 360) the pan key target is 1280.6 on the x axis.
	#[test]
	fn the_pan_key_target_is_held_to_the_shorter_side() {
		near(pan_key_target((1240.0, 360.0), window()), (1280.6, 0.0));
		let (x, y) = pan_key_target((100000.0, 360.0), window());
		assert!(x < 1400.0 && y == 0.0);
	}

	#[test]
	fn a_viewport_taller_than_wide_scales_the_other_axis() {
		let tall = player_viewport(0, 1, (720, 1280));
		let (x, y) = aim_pan_target((360.0, 1279.0), tall);
		assert!(x.abs() < 1.0 && y > 1000.0);
	}
}
