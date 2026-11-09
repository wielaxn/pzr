//! Where the mouse points in the world at the height of the player's chest: the point the aiming player turns to face (spec
//! player-locomotion PL-T1; camera K10 for the screen-to-world pair).

use pz_render_shared::projection::{LEVEL_HEIGHT_UNITS, TILE_HEIGHT_UNITS, TILE_WIDTH_UNITS};

use crate::logic::view_geometry::Viewport;

/// PL-T1, AIM-F4: the height of the aim origin above the floor, in levels (94.6 pixels at zoom 1 above the feet's row), for the pointer pair
/// the game reads (camera P10, y one less than the window pointer's). Measured: the facing the stock gave for 12 distinct pointers over 334
/// aiming cells fits the direction to the point under the pair at this height with a root-mean-square error of 0.052 degrees (largest
/// 0.091).
pub const AIM_ORIGIN_HEIGHT: f64 = 0.4927;

/// The camera as the mouse sees it: the offsets the picture is drawn with (the pan included), the zoom, the player's viewport and the level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MouseView {
	/// The offsets of the camera frame, in zoomed units.
	pub offsets: (i32, i32),
	pub zoom: f32,
	pub viewport: Viewport,
	/// The level the camera looks from; the point is above the floor of this level.
	pub level: f64,
}

/// K10: the world point (east, south) under the window pixel `mouse`, `height` levels above the floor of the view's level. The mouse is
/// taken from the viewport's corner and scaled by the zoom, and meets the picture's offsets there; the ground projection
/// `(64 (x - y), 32 (x + y) - 192 z)` is turned back.
pub fn mouse_world_point(
	view: &MouseView,
	mouse: (f32, f32),
	height: f64,
) -> (f64, f64) {
	let zoom = f64::from(view.zoom);
	let across =
		(f64::from(mouse.0) - f64::from(view.viewport.left)) * zoom + f64::from(view.offsets.0);
	let down =
		(f64::from(mouse.1) - f64::from(view.viewport.top)) * zoom + f64::from(view.offsets.1);
	let east_less_south = across / (TILE_WIDTH_UNITS / 2.0);
	let east_plus_south =
		(down + LEVEL_HEIGHT_UNITS * (view.level + height)) / (TILE_HEIGHT_UNITS / 2.0);
	((east_plus_south + east_less_south) / 2.0, (east_plus_south - east_less_south) / 2.0)
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_render_shared::projection::{Camera, FollowedPosition};

	const WINDOW: Viewport = Viewport {
		left: 0,
		top: 0,
		width: 1280,
		height: 720,
	};

	/// The view of a player at `(x, y)` on level 0 in a 1280 by 720 window at zoom `zoom`, with no pan.
	fn view_at(
		x: f64,
		y: f64,
		zoom: f32,
	) -> MouseView {
		let camera = Camera::following(
			FollowedPosition {
				x,
				y,
				level: 0.0,
			},
			f64::from(zoom),
			1280,
			720,
		);
		MouseView {
			offsets: (camera.offset_x as i32, camera.offset_y as i32),
			zoom,
			viewport: WINDOW,
			level: 0.0,
		}
	}

	/// The window pixel a world point at `height` levels is drawn at, for the same view.
	fn pixel_of(
		view: &MouseView,
		world: (f64, f64),
		height: f64,
	) -> (f32, f32) {
		let across = TILE_WIDTH_UNITS / 2.0 * (world.0 - world.1) - f64::from(view.offsets.0);
		let down = TILE_HEIGHT_UNITS / 2.0 * (world.0 + world.1)
			- LEVEL_HEIGHT_UNITS * (view.level + height)
			- f64::from(view.offsets.1);
		((across / f64::from(view.zoom)) as f32, (down / f64::from(view.zoom)) as f32)
	}

	#[test]
	fn the_pixel_a_point_is_drawn_at_gives_the_point_back() {
		for zoom in [0.5_f32, 1.0, 1.5, 2.5] {
			let view = view_at(10628.5, 9278.5, zoom);
			for world in [(10630.0, 9277.0), (10625.5, 9281.25), (10628.5, 9278.5)] {
				let pixel = pixel_of(&view, world, AIM_ORIGIN_HEIGHT);
				let back = mouse_world_point(&view, pixel, AIM_ORIGIN_HEIGHT);
				assert!((back.0 - world.0).abs() < 0.01 * f64::from(zoom), "{zoom}: {back:?}");
				assert!((back.1 - world.1).abs() < 0.01 * f64::from(zoom), "{zoom}: {back:?}");
			}
		}
	}

	/// The player's chest is drawn above its feet, which are 56 units under the window's middle: a mouse over the chest points at the player.
	#[test]
	fn the_mouse_over_the_chest_points_at_the_player() {
		let view = view_at(10628.5, 9278.5, 1.0);
		let chest = (640.0, 360.0 + 56.0 - AIM_ORIGIN_HEIGHT as f32 * 192.0);
		let point = mouse_world_point(&view, chest, AIM_ORIGIN_HEIGHT);
		assert!((point.0 - 10628.5).abs() < 0.02 && (point.1 - 9278.5).abs() < 0.02, "{point:?}");
	}

	/// A mouse straight above the player on the screen points to the north-west of it, one to its right to the north-east: the screen
	/// directions are the diagonals of the world.
	#[test]
	fn a_mouse_straight_above_points_to_the_north_west() {
		let view = view_at(10628.5, 9278.5, 1.0);
		let (x, y) = mouse_world_point(&view, (640.0, 100.0), AIM_ORIGIN_HEIGHT);
		assert!(x < 10628.5 && y < 9278.5);
		assert!(((x - 10628.5) - (y - 9278.5)).abs() < 0.05, "{x} {y}");
	}

	/// A second player's viewport starts at its own corner.
	#[test]
	fn the_viewports_corner_is_taken_off_the_mouse() {
		let mut view = view_at(10628.5, 9278.5, 1.0);
		let whole = mouse_world_point(&view, (900.0, 360.0), AIM_ORIGIN_HEIGHT);
		view.viewport.left = 100;
		let shifted = mouse_world_point(&view, (1000.0, 360.0), AIM_ORIGIN_HEIGHT);
		assert!((whole.0 - shifted.0).abs() < 1e-9 && (whole.1 - shifted.1).abs() < 1e-9);
	}
}
