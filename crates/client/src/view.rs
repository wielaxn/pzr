//! Where the camera is and how the player moves it: pan with WASD or the arrow keys, drag with the left mouse button,
//! zoom with the wheel or the plus and minus keys.
//!
//! This is the client's free camera for looking at the map. It is not a rule of the original (which follows the
//! player), so its speed is a plain constant here.

use pz_platform::{InputEvent, InputKind, Key, MouseButton};
use pz_render_shared::projection::{FollowedPosition, TILE_HEIGHT_UNITS, TILE_WIDTH_UNITS};

use crate::zoom::ZoomLevel;

/// How fast the arrow keys move the picture, in screen pixels per second.
pub const PAN_PIXELS_PER_SECOND: f64 = 600.0;
/// Updates per second of the client (the tick driver's rate).
const TICKS_PER_SECOND: f64 = 60.0;

/// The four directions of the picture a key pans toward.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct HeldDirections {
	up: bool,
	down: bool,
	left: bool,
	right: bool,
}

impl HeldDirections {
	/// The direction on screen as (right, down), each -1, 0 or 1.
	fn on_screen(self) -> (f64, f64) {
		let axis =
			|positive: bool, negative: bool| f64::from(i8::from(positive) - i8::from(negative));
		(axis(self.right, self.left), axis(self.down, self.up))
	}
}

/// A drag that started with a button press: the last mouse position seen.
#[derive(Debug, Clone, Copy)]
struct Drag {
	last: (f32, f32),
}

/// The camera: the place it looks at, the zoom and what the player is holding down.
#[derive(Debug, Clone)]
pub struct ViewState {
	start: (FollowedPosition, ZoomLevel),
	position: FollowedPosition,
	zoom: ZoomLevel,
	held: HeldDirections,
	drag: Option<Drag>,
	changed: bool,
	pan_pixels_per_second: f64,
}

impl ViewState {
	/// A camera looking at `position` with `zoom`.
	pub fn new(position: FollowedPosition, zoom: ZoomLevel) -> ViewState {
		ViewState {
			start: (position, zoom),
			position,
			zoom,
			held: HeldDirections::default(),
			drag: None,
			changed: true,
			pan_pixels_per_second: PAN_PIXELS_PER_SECOND,
		}
	}

	/// A camera that pans this many screen pixels a second while a key is held.
	pub fn with_pan_speed(mut self, pixels_per_second: f64) -> ViewState {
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

	/// Marks the picture as out of date (the window changed size, for one).
	pub fn mark_changed(&mut self) {
		self.changed = true;
	}

	/// Reacts to one input event.
	pub fn handle(&mut self, event: &InputEvent) {
		match &event.kind {
			InputKind::Key {
				key,
				pressed,
				repeat,
				..
			} if !repeat => self.handle_key(*key, *pressed),
			InputKind::MouseWheel { vertical, .. } => self.handle_wheel(*vertical),
			InputKind::MouseButton {
				button: MouseButton::Left,
				pressed,
				x,
				y,
				..
			} => self.drag = pressed.then_some(Drag { last: (*x, *y) }),
			InputKind::MouseMove { x, y, .. } => self.handle_mouse_move(*x, *y),
			InputKind::FocusLost => self.let_go_of_everything(),
			_ => {}
		}
	}

	/// Moves the camera for `ticks` updates of the keys held down.
	pub fn advance(&mut self, ticks: u32) {
		let (right, down) = self.held.on_screen();
		if ticks == 0 || (right == 0.0 && down == 0.0) {
			return;
		}
		let length = right.hypot(down);
		let pixels = self.pan_pixels_per_second / TICKS_PER_SECOND * f64::from(ticks);
		self.pan_on_screen(right / length * pixels, down / length * pixels);
	}

	fn handle_key(&mut self, key: Key, pressed: bool) {
		match key {
			Key::Letter('W') | Key::ArrowUp => self.held.up = pressed,
			Key::Letter('S') | Key::ArrowDown => self.held.down = pressed,
			Key::Letter('A') | Key::ArrowLeft => self.held.left = pressed,
			Key::Letter('D') | Key::ArrowRight => self.held.right = pressed,
			Key::Equals | Key::KeypadPlus if pressed => self.set_zoom(self.zoom.zoomed_in()),
			Key::Minus | Key::KeypadMinus if pressed => self.set_zoom(self.zoom.zoomed_out()),
			Key::Letter('R') | Key::Home if pressed => self.reset(),
			_ => {}
		}
	}

	/// Wheel away from the user zooms in, toward the user zooms out.
	fn handle_wheel(&mut self, vertical: f32) {
		if vertical > 0.0 {
			self.set_zoom(self.zoom.zoomed_in());
		} else if vertical < 0.0 {
			self.set_zoom(self.zoom.zoomed_out());
		}
	}

	fn handle_mouse_move(&mut self, x: f32, y: f32) {
		let Some(drag) = self.drag else {
			return;
		};
		let moved = (f64::from(x - drag.last.0), f64::from(y - drag.last.1));
		self.drag = Some(Drag { last: (x, y) });
		// The world follows the mouse, so the camera moves the other way.
		self.pan_on_screen(-moved.0, -moved.1);
	}

	/// Moves the camera by a number of screen pixels (right, down). The pixels are the picture's, so at a zoom of 2
	/// a pixel is two units of the world's screen space.
	fn pan_on_screen(&mut self, right_pixels: f64, down_pixels: f64) {
		let zoom = self.zoom.factor();
		let (dx, dy) = screen_units_to_world(right_pixels * zoom, down_pixels * zoom);
		self.position.x += dx;
		self.position.y += dy;
		self.changed = true;
	}

	fn set_zoom(&mut self, zoom: ZoomLevel) {
		if zoom != self.zoom {
			self.zoom = zoom;
			self.changed = true;
		}
	}

	fn reset(&mut self) {
		(self.position, self.zoom) = self.start;
		self.changed = true;
	}

	fn let_go_of_everything(&mut self) {
		self.held = HeldDirections::default();
		self.drag = None;
	}
}

/// A step on the screen (right, down, in units) as the step of the world's x and y that makes it. The inverse of the
/// ground projection `screen = (64 (x - y), 32 (x + y))` of spec `render.projection.world.001`.
pub fn screen_units_to_world(right_units: f64, down_units: f64) -> (f64, f64) {
	let across = right_units / TILE_WIDTH_UNITS;
	let down = down_units / TILE_HEIGHT_UNITS;
	(across + down, down - across)
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_render_shared::projection::world_to_screen_units;

	fn at(x: f64, y: f64) -> FollowedPosition {
		FollowedPosition { x, y, level: 0.0 }
	}

	fn key(key: Key, pressed: bool) -> InputEvent {
		InputEvent::for_first_player(InputKind::Key {
			key,
			scancode: 0,
			pressed,
			repeat: false,
			modifiers: Default::default(),
		})
	}

	fn wheel(vertical: f32) -> InputEvent {
		InputEvent::for_first_player(InputKind::MouseWheel {
			horizontal: 0.0,
			vertical,
		})
	}

	fn mouse(kind: InputKind) -> InputEvent {
		InputEvent::for_first_player(kind)
	}

	fn screen_position(position: FollowedPosition) -> (f64, f64) {
		world_to_screen_units(position.x, position.y, position.level)
	}

	#[test]
	fn a_world_step_made_from_a_screen_step_lands_on_it() {
		let (dx, dy) = screen_units_to_world(128.0, 96.0);
		let (sx, sy) = world_to_screen_units(dx, dy, 0.0);
		assert!((sx - 128.0).abs() < 1e-9 && (sy - 96.0).abs() < 1e-9);
	}

	#[test]
	fn w_pans_the_picture_up_and_d_pans_it_right() {
		let mut view = ViewState::new(at(100.0, 100.0), ZoomLevel::NORMAL);
		let before = screen_position(view.position());
		view.handle(&key(Key::Letter('W'), true));
		view.advance(60);
		let after = screen_position(view.position());
		assert!(
			(after.0 - before.0).abs() < 1e-6,
			"straight up does not move sideways"
		);
		assert!(
			(before.1 - after.1 - PAN_PIXELS_PER_SECOND).abs() < 1e-6,
			"one second up moves the camera by the speed in pixels at zoom 1"
		);
		view.handle(&key(Key::Letter('W'), false));
		view.handle(&key(Key::ArrowRight, true));
		view.advance(30);
		let right = screen_position(view.position());
		assert!((right.0 - after.0 - PAN_PIXELS_PER_SECOND / 2.0).abs() < 1e-6);
	}

	#[test]
	fn two_keys_together_move_diagonally_at_the_same_speed() {
		let mut view = ViewState::new(at(0.0, 0.0), ZoomLevel::NORMAL);
		view.handle(&key(Key::Letter('W'), true));
		view.handle(&key(Key::Letter('D'), true));
		view.advance(60);
		let (sx, sy) = screen_position(view.position());
		assert!((sx.hypot(sy) - PAN_PIXELS_PER_SECOND).abs() < 1e-6);
	}

	#[test]
	fn opposite_keys_cancel_and_releasing_stops_the_pan() {
		let mut view = ViewState::new(at(5.0, 5.0), ZoomLevel::NORMAL);
		view.handle(&key(Key::Letter('A'), true));
		view.handle(&key(Key::Letter('D'), true));
		view.advance(10);
		assert_eq!((view.position().x, view.position().y), (5.0, 5.0));
		view.handle(&key(Key::Letter('A'), false));
		view.handle(&key(Key::Letter('D'), false));
		view.advance(10);
		assert_eq!((view.position().x, view.position().y), (5.0, 5.0));
	}

	#[test]
	fn a_held_key_does_not_pan_without_an_update() {
		let mut view = ViewState::new(at(5.0, 5.0), ZoomLevel::NORMAL);
		view.handle(&key(Key::Letter('S'), true));
		view.advance(0);
		assert_eq!((view.position().x, view.position().y), (5.0, 5.0));
	}

	#[test]
	fn the_wheel_zooms_in_away_from_the_user_and_out_toward_the_user() {
		let mut view = ViewState::new(at(0.0, 0.0), ZoomLevel::NORMAL);
		view.handle(&wheel(1.0));
		assert_eq!(view.zoom_factor(), 0.75);
		view.handle(&wheel(-1.0));
		view.handle(&wheel(-1.0));
		assert_eq!(view.zoom_factor(), 1.25);
		view.handle(&wheel(0.0));
		assert_eq!(view.zoom_factor(), 1.25);
	}

	#[test]
	fn the_zoom_changes_the_picture_only_when_the_level_changes() {
		let mut view = ViewState::new(at(0.0, 0.0), ZoomLevel::nearest(0.25));
		view.take_changed();
		view.handle(&wheel(1.0));
		assert!(!view.take_changed(), "already at the closest zoom");
		view.handle(&wheel(-1.0));
		assert!(view.take_changed());
		assert!(!view.take_changed());
	}

	#[test]
	fn dragging_moves_the_world_with_the_mouse() {
		let mut view = ViewState::new(at(50.0, 50.0), ZoomLevel::NORMAL);
		let before = screen_position(view.position());
		view.handle(&mouse(InputKind::MouseButton {
			button: MouseButton::Left,
			pressed: true,
			x: 100.0,
			y: 100.0,
			clicks: 1,
		}));
		view.handle(&mouse(InputKind::MouseMove {
			x: 130.0,
			y: 90.0,
			dx: 30.0,
			dy: -10.0,
		}));
		let after = screen_position(view.position());
		assert!(
			(before.0 - after.0 - 30.0).abs() < 1e-6,
			"dragged right, the camera went left"
		);
		assert!(
			(before.1 - after.1 + 10.0).abs() < 1e-6,
			"dragged up, the camera went down"
		);
	}

	#[test]
	fn moving_the_mouse_without_a_drag_or_after_release_does_nothing() {
		let mut view = ViewState::new(at(50.0, 50.0), ZoomLevel::NORMAL);
		let moved = mouse(InputKind::MouseMove {
			x: 10.0,
			y: 10.0,
			dx: 5.0,
			dy: 5.0,
		});
		view.handle(&moved);
		assert_eq!((view.position().x, view.position().y), (50.0, 50.0));
		let button = |pressed| {
			mouse(InputKind::MouseButton {
				button: MouseButton::Left,
				pressed,
				x: 0.0,
				y: 0.0,
				clicks: 1,
			})
		};
		view.handle(&button(true));
		view.handle(&button(false));
		view.handle(&moved);
		assert_eq!((view.position().x, view.position().y), (50.0, 50.0));
	}

	#[test]
	fn a_drag_moves_further_in_the_world_when_zoomed_out() {
		let drag_by = |zoom: f64| {
			let mut view = ViewState::new(at(0.0, 0.0), ZoomLevel::nearest(zoom));
			view.handle(&mouse(InputKind::MouseButton {
				button: MouseButton::Left,
				pressed: true,
				x: 0.0,
				y: 0.0,
				clicks: 1,
			}));
			view.handle(&mouse(InputKind::MouseMove {
				x: 64.0,
				y: 0.0,
				dx: 64.0,
				dy: 0.0,
			}));
			screen_position(view.position()).0.abs()
		};
		assert_eq!(drag_by(2.0), 2.0 * drag_by(1.0));
	}

	#[test]
	fn losing_focus_lets_go_of_the_keys() {
		let mut view = ViewState::new(at(1.0, 1.0), ZoomLevel::NORMAL);
		view.handle(&key(Key::Letter('W'), true));
		view.handle(&mouse(InputKind::FocusLost));
		view.advance(60);
		assert_eq!((view.position().x, view.position().y), (1.0, 1.0));
	}

	#[test]
	fn reset_returns_to_the_start_position_and_zoom() {
		let mut view = ViewState::new(at(7.0, 8.0), ZoomLevel::NORMAL);
		view.handle(&key(Key::Letter('D'), true));
		view.advance(20);
		view.handle(&wheel(-1.0));
		view.handle(&key(Key::Letter('R'), true));
		assert_eq!((view.position().x, view.position().y), (7.0, 8.0));
		assert_eq!(view.zoom_factor(), 1.0);
	}

	#[test]
	fn plus_and_minus_step_the_zoom_and_key_repeats_are_ignored() {
		let mut view = ViewState::new(at(0.0, 0.0), ZoomLevel::NORMAL);
		view.handle(&key(Key::Minus, true));
		assert_eq!(view.zoom_factor(), 1.25);
		view.handle(&key(Key::KeypadPlus, true));
		assert_eq!(view.zoom_factor(), 1.0);
		let repeat = InputEvent::for_first_player(InputKind::Key {
			key: Key::Minus,
			scancode: 0,
			pressed: true,
			repeat: true,
			modifiers: Default::default(),
		});
		view.handle(&repeat);
		assert_eq!(view.zoom_factor(), 1.0);
	}
}
