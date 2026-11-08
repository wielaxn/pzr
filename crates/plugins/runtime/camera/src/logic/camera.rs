//! Where the camera is and how the player's actions move it: pan, drag and zoom.
//!
//! This is the client's free camera for looking at the map. It is not a rule of the original (which follows the player), so its speed
//! is a plain constant. The rules are those of the view state, without the event handling: the systems of the controls plugin
//! read the action state and call these methods.

use pz_render_shared::projection::{FollowedPosition, screen_units_to_world};

use crate::logic::zoom::ZoomLevel;

/// How fast the arrow keys move the picture, in screen pixels per second.
pub const PAN_PIXELS_PER_SECOND: f64 = 600.0;

/// Updates per second of the client (the tick driver's rate).
const TICKS_PER_SECOND: f64 = 60.0;

/// The four directions of the picture a key pans toward.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HeldDirections {
	pub up: bool,
	pub down: bool,
	pub left: bool,
	pub right: bool,
}

impl HeldDirections {
	/// The direction on screen as (right, down), each -1, 0 or 1.
	pub fn on_screen(self) -> (f64, f64) {
		let axis =
			|positive: bool, negative: bool| f64::from(i8::from(positive) - i8::from(negative));
		(axis(self.right, self.left), axis(self.down, self.up))
	}
}

impl HeldDirections {
	/// The direction of the held keys in the world's axes (east, south), a vector of length 1, or (0, 0) when nothing is held or the keys
	/// cancel. The world's axes run diagonally across the picture; two keys give a diagonal on the screen of the same length.
	pub fn world_direction(self) -> (f64, f64) {
		let (right, down) = self.on_screen();
		if right == 0.0 && down == 0.0 {
			return (0.0, 0.0);
		}
		let (east, south) = screen_units_to_world(right, down);
		let length = east.hypot(south);
		(east / length, south / length)
	}
}

/// The camera: the place it looks at, the zoom and the directions held down.
#[derive(Debug, Clone)]
pub struct Camera {
	start: (FollowedPosition, ZoomLevel),
	position: FollowedPosition,
	zoom: ZoomLevel,
	held: HeldDirections,
	changed: bool,
	pan_pixels_per_second: f64,
}

impl Camera {
	/// A camera looking at `position` with `zoom`.
	pub fn new(
		position: FollowedPosition,
		zoom: ZoomLevel,
	) -> Camera {
		Camera {
			start: (position, zoom),
			position,
			zoom,
			held: HeldDirections::default(),
			changed: true,
			pan_pixels_per_second: PAN_PIXELS_PER_SECOND,
		}
	}

	/// A camera that pans this many screen pixels a second while a key is held.
	pub fn with_pan_speed(
		mut self,
		pixels_per_second: f64,
	) -> Camera {
		self.pan_pixels_per_second = pixels_per_second;
		self
	}

	/// The world place the camera looks at.
	pub fn position(&self) -> FollowedPosition {
		self.position
	}

	/// The zoom factor.
	pub fn zoom_factor(&self) -> f64 {
		self.zoom.factor()
	}

	/// Whether a key is held that moves the camera: the picture keeps changing with every update.
	pub fn is_moving(&self) -> bool {
		self.held.on_screen() != (0.0, 0.0)
	}

	/// True once after the camera or zoom changed, so the picture has to be drawn again.
	pub fn take_changed(&mut self) -> bool {
		std::mem::take(&mut self.changed)
	}

	/// Moves the camera for `ticks` updates of the directions held down, and remembers them.
	pub fn pan_held(
		&mut self,
		held: HeldDirections,
		ticks: u32,
	) {
		self.held = held;
		let (right, down) = held.on_screen();
		if ticks == 0 || (right == 0.0 && down == 0.0) {
			return;
		}
		let length = right.hypot(down);
		let pixels = self.pan_pixels_per_second / TICKS_PER_SECOND * f64::from(ticks);
		self.pan_on_screen(right / length * pixels, down / length * pixels);
	}

	/// Moves the camera by a number of screen pixels (right, down). The pixels are the picture's, so at a zoom of 2 a pixel is two
	/// units of the world's screen space.
	pub fn pan_on_screen(
		&mut self,
		right_pixels: f64,
		down_pixels: f64,
	) {
		let zoom = self.zoom.factor();
		let (dx, dy) = screen_units_to_world(right_pixels * zoom, down_pixels * zoom);
		self.position.x += dx;
		self.position.y += dy;
		self.changed = true;
	}

	/// Drags the world with the mouse by this many pixels (right, down): the camera moves the other way.
	pub fn drag_by(
		&mut self,
		right_pixels: f64,
		down_pixels: f64,
	) {
		self.pan_on_screen(-right_pixels, -down_pixels);
	}

	/// One step closer.
	pub fn zoom_in(&mut self) {
		self.set_zoom(self.zoom.zoomed_in());
	}

	/// One step further away.
	pub fn zoom_out(&mut self) {
		self.set_zoom(self.zoom.zoomed_out());
	}

	fn set_zoom(
		&mut self,
		zoom: ZoomLevel,
	) {
		if zoom != self.zoom {
			self.zoom = zoom;
			self.changed = true;
		}
	}

	/// Looks at `position` (the player the camera follows).
	pub fn follow(
		&mut self,
		position: FollowedPosition,
	) {
		if position != self.position {
			self.position = position;
			self.changed = true;
		}
	}

	/// Back to the place and zoom the camera started with.
	pub fn reset(&mut self) {
		(self.position, self.zoom) = self.start;
		self.changed = true;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn holding(
		up: bool,
		down: bool,
		left: bool,
		right: bool,
	) -> HeldDirections {
		HeldDirections {
			up,
			down,
			left,
			right,
		}
	}

	#[test]
	fn nothing_held_or_opposite_keys_give_no_direction() {
		assert_eq!(HeldDirections::default().world_direction(), (0.0, 0.0));
		assert_eq!(holding(true, true, false, false).world_direction(), (0.0, 0.0));
	}

	#[test]
	fn the_world_direction_has_length_one_for_every_key_combination() {
		for held in [
			holding(true, false, false, false),
			holding(false, false, true, false),
			holding(false, true, false, true),
		] {
			let (east, south) = held.world_direction();
			assert!((east.hypot(south) - 1.0).abs() < 1e-9);
		}
	}

	#[test]
	fn right_on_the_screen_is_east_and_north_in_the_world() {
		let (east, south) = holding(false, false, false, true).world_direction();
		assert!(east > 0.0 && south < 0.0);
	}
	use pz_render_shared::projection::world_to_screen_units;

	fn at(
		x: f64,
		y: f64,
	) -> FollowedPosition {
		FollowedPosition {
			x,
			y,
			level: 0.0,
		}
	}

	fn screen_position(position: FollowedPosition) -> (f64, f64) {
		world_to_screen_units(position.x, position.y, position.level)
	}

	const UP: HeldDirections = HeldDirections {
		up: true,
		down: false,
		left: false,
		right: false,
	};
	const RIGHT: HeldDirections = HeldDirections {
		up: false,
		down: false,
		left: false,
		right: true,
	};

	#[test]
	fn up_pans_the_picture_up_and_right_pans_it_right() {
		let mut camera = Camera::new(at(100.0, 100.0), ZoomLevel::NORMAL);
		let before = screen_position(camera.position());
		camera.pan_held(UP, 60);
		let after = screen_position(camera.position());
		assert!((after.0 - before.0).abs() < 1e-6, "straight up does not move sideways");
		assert!(
			(before.1 - after.1 - PAN_PIXELS_PER_SECOND).abs() < 1e-6,
			"one second up moves the camera by the speed in pixels at zoom 1"
		);
		camera.pan_held(RIGHT, 30);
		let right = screen_position(camera.position());
		assert!((right.0 - after.0 - PAN_PIXELS_PER_SECOND / 2.0).abs() < 1e-6);
	}

	#[test]
	fn two_directions_together_move_diagonally_at_the_same_speed() {
		let mut camera = Camera::new(at(0.0, 0.0), ZoomLevel::NORMAL);
		camera.pan_held(
			HeldDirections {
				up: true,
				right: true,
				..HeldDirections::default()
			},
			60,
		);
		let (sx, sy) = screen_position(camera.position());
		assert!((sx.hypot(sy) - PAN_PIXELS_PER_SECOND).abs() < 1e-6);
	}

	#[test]
	fn opposite_directions_cancel() {
		let mut camera = Camera::new(at(5.0, 5.0), ZoomLevel::NORMAL);
		camera.pan_held(
			HeldDirections {
				left: true,
				right: true,
				..HeldDirections::default()
			},
			10,
		);
		assert_eq!((camera.position().x, camera.position().y), (5.0, 5.0));
		assert!(!camera.is_moving());
	}

	#[test]
	fn a_held_direction_does_not_pan_without_an_update() {
		let mut camera = Camera::new(at(5.0, 5.0), ZoomLevel::NORMAL);
		camera.pan_held(UP, 0);
		assert_eq!((camera.position().x, camera.position().y), (5.0, 5.0));
		assert!(camera.is_moving(), "it is still held");
	}

	#[test]
	fn the_zoom_changes_the_picture_only_when_the_level_changes() {
		let mut camera = Camera::new(at(0.0, 0.0), ZoomLevel::nearest(0.25));
		camera.take_changed();
		camera.zoom_in();
		assert!(!camera.take_changed(), "already at the closest zoom");
		camera.zoom_out();
		assert!(camera.take_changed());
		assert!(!camera.take_changed());
	}

	#[test]
	fn dragging_moves_the_world_with_the_mouse() {
		let mut camera = Camera::new(at(50.0, 50.0), ZoomLevel::NORMAL);
		let before = screen_position(camera.position());
		camera.drag_by(30.0, -10.0);
		let after = screen_position(camera.position());
		assert!((before.0 - after.0 - 30.0).abs() < 1e-6, "dragged right, the camera went left");
		assert!((before.1 - after.1 + 10.0).abs() < 1e-6, "dragged up, the camera went down");
	}

	#[test]
	fn a_drag_moves_further_in_the_world_when_zoomed_out() {
		let drag_by = |zoom: f64| {
			let mut camera = Camera::new(at(0.0, 0.0), ZoomLevel::nearest(zoom));
			camera.drag_by(64.0, 0.0);
			screen_position(camera.position()).0.abs()
		};
		assert_eq!(drag_by(2.0), 2.0 * drag_by(1.0));
	}

	#[test]
	fn reset_returns_to_the_start_position_and_zoom() {
		let mut camera = Camera::new(at(7.0, 8.0), ZoomLevel::NORMAL);
		camera.pan_held(RIGHT, 20);
		camera.zoom_out();
		camera.reset();
		assert_eq!((camera.position().x, camera.position().y), (7.0, 8.0));
		assert_eq!(camera.zoom_factor(), 1.0);
	}
}
