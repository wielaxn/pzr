//! The typed events of the window library as raw input events for the input plugin.

use pz_entities::hecs::Entity;
use pz_input::{DEVICE_ID_KEYBOARD, DEVICE_ID_MOUSE, DeviceId, PhysicalKey, RawInputEvent};

use crate::logic::key_mapping::{
	physical_key_of_gamepad_axis, physical_key_of_gamepad_button, physical_key_of_mouse_button,
	physical_key_of_scancode,
};
use crate::types::event::InputKind;

/// A stick or trigger must pass this before it counts as pressed.
pub const GAMEPAD_DEADZONE: f32 = 0.1;

/// The raw events an event stands for, in order; none for events that are not input (window events, text, pads coming and going)
/// and for the repeats of a held key.
pub fn raw_events_of(
	kind: &InputKind,
	timestamp: f64,
	window: Option<Entity>,
) -> Vec<RawInputEvent> {
	let mut events = match kind {
		InputKind::Key {
			scancode,
			pressed,
			repeat: false,
			..
		} => key_events(*scancode, *pressed, timestamp),
		InputKind::MouseMove {
			x,
			y,
			dx,
			dy,
		} => mouse_move_events(*x, *y, *dx, *dy, timestamp),
		InputKind::MouseButton {
			button,
			pressed,
			x,
			y,
			..
		} => mouse_button_events(
			physical_key_of_mouse_button(*button),
			*pressed,
			(*x, *y),
			timestamp,
		),
		InputKind::MouseWheel {
			horizontal,
			vertical,
		} => wheel_events(*horizontal, *vertical, timestamp),
		InputKind::GamepadButton {
			controller,
			button,
			pressed,
		} => physical_key_of_gamepad_button(*button)
			.map(|key| {
				RawInputEvent::button(key, *pressed, timestamp, DeviceId(controller.0 as i32))
			})
			.into_iter()
			.collect(),
		InputKind::GamepadAxis {
			controller,
			axis,
			value,
		} => vec![gamepad_axis_event(
			physical_key_of_gamepad_axis(*axis),
			*value,
			timestamp,
			DeviceId(controller.0 as i32),
		)],
		_ => Vec::new(),
	};
	let from_a_window = matches!(
		kind,
		InputKind::Key { .. }
			| InputKind::MouseMove { .. }
			| InputKind::MouseButton { .. }
			| InputKind::MouseWheel { .. }
	);
	if from_a_window {
		events.iter_mut().for_each(|event| event.window = window);
	}
	events
}

fn key_events(
	scancode: u32,
	pressed: bool,
	timestamp: f64,
) -> Vec<RawInputEvent> {
	physical_key_of_scancode(scancode)
		.map(|key| RawInputEvent::button(key, pressed, timestamp, DEVICE_ID_KEYBOARD))
		.into_iter()
		.collect()
}

fn pointer_events(
	(x, y): (f32, f32),
	timestamp: f64,
) -> [RawInputEvent; 2] {
	[
		RawInputEvent::analog(PhysicalKey::MousePositionX, x, timestamp, DEVICE_ID_MOUSE),
		RawInputEvent::analog(PhysicalKey::MousePositionY, y, timestamp, DEVICE_ID_MOUSE),
	]
}

fn mouse_move_events(
	x: f32,
	y: f32,
	dx: f32,
	dy: f32,
	timestamp: f64,
) -> Vec<RawInputEvent> {
	let mut events = Vec::new();
	if dx != 0.0 {
		events.push(RawInputEvent::analog(PhysicalKey::MouseMoveX, dx, timestamp, DEVICE_ID_MOUSE));
	}
	if dy != 0.0 {
		events.push(RawInputEvent::analog(PhysicalKey::MouseMoveY, dy, timestamp, DEVICE_ID_MOUSE));
	}
	events.extend(pointer_events((x, y), timestamp));
	events
}

// pzr:dev D015 a button event is preceded by the pointer position, so a press with no motion before it still knows where it happened
/// A button event is preceded by the pointer's position, so a press that no motion came before still knows where it happened.
fn mouse_button_events(
	button: PhysicalKey,
	pressed: bool,
	position: (f32, f32),
	timestamp: f64,
) -> Vec<RawInputEvent> {
	let mut events = pointer_events(position, timestamp).to_vec();
	events.push(RawInputEvent::button(button, pressed, timestamp, DEVICE_ID_MOUSE));
	events
}

fn wheel_events(
	horizontal: f32,
	vertical: f32,
	timestamp: f64,
) -> Vec<RawInputEvent> {
	let mut events = Vec::new();
	if horizontal != 0.0 {
		events.push(RawInputEvent::analog(
			PhysicalKey::MouseWheelX,
			horizontal,
			timestamp,
			DEVICE_ID_MOUSE,
		));
	}
	if vertical != 0.0 {
		events.push(RawInputEvent::analog(
			PhysicalKey::MouseWheelY,
			vertical,
			timestamp,
			DEVICE_ID_MOUSE,
		));
	}
	events
}

fn gamepad_axis_event(
	key: PhysicalKey,
	value: f32,
	timestamp: f64,
	device_id: DeviceId,
) -> RawInputEvent {
	RawInputEvent {
		physical_input: key,
		pressed: value.abs() > GAMEPAD_DEADZONE,
		value: value.clamp(-1.0, 1.0),
		timestamp,
		device_id,
		window: None,
	}
}

/// Release events for everything a window left held down (the window lost focus), so nothing stays pressed that no event will release.
pub fn releases_for_held_inputs(
	held: impl Iterator<Item = PhysicalKey>,
	timestamp: f64,
) -> Vec<RawInputEvent> {
	held.filter_map(|key| {
		key.fixed_device().map(|device| RawInputEvent::button(key, false, timestamp, device))
	})
	.collect()
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::types::event::{GamepadAxis, KeyModifiers, MouseButton};
	use crate::types::keys::Key;
	use crate::types::player::ControllerId;
	use sdl3::keyboard::Scancode;

	fn key(
		scancode: Scancode,
		pressed: bool,
		repeat: bool,
	) -> InputKind {
		InputKind::Key {
			key: Key::Other(0),
			scancode: scancode as i32 as u32,
			pressed,
			repeat,
			modifiers: KeyModifiers::default(),
		}
	}

	#[test]
	fn a_key_press_is_one_keyboard_button_event() {
		let events = raw_events_of(&key(Scancode::D, true, false), 5.0, None);
		assert_eq!(
			events,
			vec![RawInputEvent::button(PhysicalKey::KeyD, true, 5.0, DEVICE_ID_KEYBOARD)]
		);
	}

	#[test]
	fn a_repeat_of_a_held_key_is_dropped() {
		assert!(raw_events_of(&key(Scancode::D, true, true), 5.0, None).is_empty());
	}

	#[test]
	fn mouse_motion_gives_movement_where_it_is_not_zero_and_the_position() {
		let kind = InputKind::MouseMove {
			x: 10.0,
			y: 20.0,
			dx: 3.0,
			dy: 0.0,
		};
		let inputs: Vec<PhysicalKey> =
			raw_events_of(&kind, 1.0, None).iter().map(|event| event.physical_input).collect();
		assert_eq!(
			inputs,
			[PhysicalKey::MouseMoveX, PhysicalKey::MousePositionX, PhysicalKey::MousePositionY]
		);
	}

	#[test]
	fn a_button_is_preceded_by_the_position() {
		let kind = InputKind::MouseButton {
			button: MouseButton::Left,
			pressed: true,
			x: 400.0,
			y: 300.0,
			clicks: 1,
		};
		let events = raw_events_of(&kind, 1.0, None);
		assert_eq!(events.len(), 3);
		assert_eq!(events[0].value, 400.0);
		assert_eq!(events[1].value, 300.0);
		assert_eq!(events[2].physical_input, PhysicalKey::MouseButtonLeft);
	}

	#[test]
	fn the_wheel_gives_only_the_axes_that_turned() {
		let kind = InputKind::MouseWheel {
			horizontal: 0.0,
			vertical: -1.0,
		};
		let events = raw_events_of(&kind, 1.0, None);
		assert_eq!(events.len(), 1);
		assert_eq!(events[0].physical_input, PhysicalKey::MouseWheelY);
	}

	#[test]
	fn a_stick_inside_the_deadzone_is_not_pressed() {
		let axis = |value| InputKind::GamepadAxis {
			controller: ControllerId(7),
			axis: GamepadAxis::LeftX,
			value,
		};
		assert!(!raw_events_of(&axis(0.05), 1.0, None)[0].pressed);
		let moved = raw_events_of(&axis(0.5), 1.0, None);
		assert!(moved[0].pressed);
		assert_eq!(moved[0].device_id, DeviceId(7));
	}

	#[test]
	fn held_keys_and_buttons_are_released_on_their_own_devices() {
		let held = [PhysicalKey::KeyW, PhysicalKey::MouseButtonLeft, PhysicalKey::GamepadStart];
		let events = releases_for_held_inputs(held.into_iter(), 9.0);
		assert_eq!(events.len(), 2);
		assert_eq!(events[0].device_id, DEVICE_ID_KEYBOARD);
		assert_eq!(events[1].device_id, DEVICE_ID_MOUSE);
		assert!(events.iter().all(|event| !event.pressed));
	}

	#[test]
	fn text_and_window_events_are_not_raw_input() {
		assert!(raw_events_of(&InputKind::Text("a".into()), 1.0, None).is_empty());
		assert!(raw_events_of(&InputKind::FocusLost, 1.0, None).is_empty());
	}
}
