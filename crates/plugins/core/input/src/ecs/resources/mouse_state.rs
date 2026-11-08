//! Where the pointer is, which buttons are down and how the wheel turned, in the order it happened.

use std::collections::BTreeMap;

use crate::types::physical_key::PhysicalKey;

/// The pointer in pixels of the window's drawing area. Dragging, panning and zooming read it; the action state keeps only the newest
/// value of an input per frame, which would lose where a press began and how many notches the wheel turned.
#[derive(Debug, Default)]
pub struct ResourceMouseState {
	pub x: f32,
	pub y: f32,
	/// Where each mouse button last went down.
	pub press_position: BTreeMap<PhysicalKey, (f32, f32)>,
	/// The mouse buttons that are down.
	pub down: Vec<PhysicalKey>,
	/// The vertical wheel events of this frame, in order; positive is away from the user.
	pub wheel_steps: Vec<f32>,
}

impl ResourceMouseState {
	/// Whether the button is down.
	pub fn is_down(
		&self,
		button: PhysicalKey,
	) -> bool {
		self.down.contains(&button)
	}

	/// Where the button last went down.
	pub fn pressed_at(
		&self,
		button: PhysicalKey,
	) -> Option<(f32, f32)> {
		self.press_position.get(&button).copied()
	}
}
