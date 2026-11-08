//! Window-library events to our [`InputEvent`]s. Pure functions, so they are tested without a window.

use sdl3::event::{Event, WindowEvent};
use sdl3::gamepad::{Axis, Button};
use sdl3::keyboard::{Mod, Scancode};
use sdl3::mouse::{MouseButton as LibraryMouseButton, MouseWheelDirection};

use crate::types::event::{
	GamepadAxis, GamepadButton, InputEvent, InputKind, KeyModifiers, MouseButton,
};
use crate::types::keys::Key;
use crate::types::player::ControllerId;

/// A stick reads -32768 to 32767; this turns it into -1 to 1.
const STICK_FULL_SCALE: f32 = 32768.0;
/// A trigger reads 0 to 32767.
const TRIGGER_FULL_SCALE: f32 = 32767.0;
/// The letter keys in alphabetical order.
const LETTER_KEYS: [Scancode; 26] = [
	Scancode::A,
	Scancode::B,
	Scancode::C,
	Scancode::D,
	Scancode::E,
	Scancode::F,
	Scancode::G,
	Scancode::H,
	Scancode::I,
	Scancode::J,
	Scancode::K,
	Scancode::L,
	Scancode::M,
	Scancode::N,
	Scancode::O,
	Scancode::P,
	Scancode::Q,
	Scancode::R,
	Scancode::S,
	Scancode::T,
	Scancode::U,
	Scancode::V,
	Scancode::W,
	Scancode::X,
	Scancode::Y,
	Scancode::Z,
];
/// F1 to F12 in order.
const FUNCTION_KEYS: [Scancode; 12] = [
	Scancode::F1,
	Scancode::F2,
	Scancode::F3,
	Scancode::F4,
	Scancode::F5,
	Scancode::F6,
	Scancode::F7,
	Scancode::F8,
	Scancode::F9,
	Scancode::F10,
	Scancode::F11,
	Scancode::F12,
];

/// The event for the first local player that a library event means, or `None` for the many events the client does
/// not use (touch, pen, drops, joystick events of gamepads, window moves).
pub fn convert_event(event: &Event) -> Option<InputEvent> {
	convert_kind(event).map(InputEvent::for_first_player)
}

fn convert_kind(event: &Event) -> Option<InputKind> {
	match event {
		Event::Quit {
			..
		} => Some(InputKind::CloseRequested),
		Event::Window {
			win_event,
			..
		} => convert_window_event(win_event),
		Event::KeyDown {
			..
		}
		| Event::KeyUp {
			..
		} => convert_key(event),
		Event::TextInput {
			text,
			..
		} => Some(InputKind::Text(text.clone())),
		Event::MouseMotion {
			x,
			y,
			xrel,
			yrel,
			..
		} => Some(InputKind::MouseMove {
			x: *x,
			y: *y,
			dx: *xrel,
			dy: *yrel,
		}),
		Event::MouseButtonDown {
			..
		}
		| Event::MouseButtonUp {
			..
		} => convert_mouse_button(event),
		Event::MouseWheel {
			x,
			y,
			direction,
			..
		} => Some(convert_wheel(*x, *y, direction)),
		_ => convert_gamepad(event),
	}
}

fn convert_window_event(event: &WindowEvent) -> Option<InputKind> {
	match event {
		WindowEvent::PixelSizeChanged(width, height) => Some(InputKind::Resized {
			width: u32::try_from(*width).ok()?,
			height: u32::try_from(*height).ok()?,
		}),
		WindowEvent::CloseRequested => Some(InputKind::CloseRequested),
		WindowEvent::Exposed => Some(InputKind::Exposed),
		WindowEvent::FocusGained => Some(InputKind::FocusGained),
		WindowEvent::FocusLost => Some(InputKind::FocusLost),
		_ => None,
	}
}

fn convert_key(event: &Event) -> Option<InputKind> {
	let (scancode, keymod, repeat, pressed) = match event {
		Event::KeyDown {
			scancode,
			keymod,
			repeat,
			..
		} => (scancode, keymod, repeat, true),
		Event::KeyUp {
			scancode,
			keymod,
			repeat,
			..
		} => (scancode, keymod, repeat, false),
		_ => return None,
	};
	let scancode = (*scancode)?;
	Some(InputKind::Key {
		key: key_of(scancode),
		scancode: scancode as i32 as u32,
		pressed,
		repeat: *repeat,
		modifiers: modifiers_of(*keymod),
	})
}

fn modifiers_of(keymod: Mod) -> KeyModifiers {
	KeyModifiers {
		shift: keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD),
		control: keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD),
		alt: keymod.intersects(Mod::LALTMOD | Mod::RALTMOD),
	}
}

/// The physical key of a scancode.
pub fn key_of(scancode: Scancode) -> Key {
	if let Some(letter) = letter_of(scancode) {
		return Key::Letter(letter);
	}
	if let Some(digit) = digit_of(scancode) {
		return Key::Digit(digit);
	}
	if let Some(index) = FUNCTION_KEYS.iter().position(|&f| f == scancode) {
		return Key::Function(index as u8 + 1);
	}
	named_key_of(scancode).unwrap_or(Key::Other(scancode as i32 as u32))
}

fn letter_of(scancode: Scancode) -> Option<char> {
	let index = LETTER_KEYS.iter().position(|&k| k == scancode)?;
	char::from_u32(u32::from(b'A') + index as u32)
}

fn digit_of(scancode: Scancode) -> Option<char> {
	match scancode {
		Scancode::_0 => Some('0'),
		Scancode::_1 => Some('1'),
		Scancode::_2 => Some('2'),
		Scancode::_3 => Some('3'),
		Scancode::_4 => Some('4'),
		Scancode::_5 => Some('5'),
		Scancode::_6 => Some('6'),
		Scancode::_7 => Some('7'),
		Scancode::_8 => Some('8'),
		Scancode::_9 => Some('9'),
		_ => None,
	}
}

fn named_key_of(scancode: Scancode) -> Option<Key> {
	Some(match scancode {
		Scancode::Up => Key::ArrowUp,
		Scancode::Down => Key::ArrowDown,
		Scancode::Left => Key::ArrowLeft,
		Scancode::Right => Key::ArrowRight,
		Scancode::Space => Key::Space,
		Scancode::Return | Scancode::KpEnter => Key::Enter,
		Scancode::Escape => Key::Escape,
		Scancode::Tab => Key::Tab,
		Scancode::Backspace => Key::Backspace,
		Scancode::Delete => Key::Delete,
		Scancode::Insert => Key::Insert,
		Scancode::Home => Key::Home,
		Scancode::End => Key::End,
		Scancode::PageUp => Key::PageUp,
		Scancode::PageDown => Key::PageDown,
		Scancode::Minus => Key::Minus,
		Scancode::Equals => Key::Equals,
		Scancode::KpPlus => Key::KeypadPlus,
		Scancode::KpMinus => Key::KeypadMinus,
		Scancode::LShift => Key::LeftShift,
		Scancode::RShift => Key::RightShift,
		Scancode::LCtrl => Key::LeftControl,
		Scancode::RCtrl => Key::RightControl,
		Scancode::LAlt => Key::LeftAlt,
		Scancode::RAlt => Key::RightAlt,
		_ => return None,
	})
}

fn convert_mouse_button(event: &Event) -> Option<InputKind> {
	let (button, clicks, x, y, pressed) = match event {
		Event::MouseButtonDown {
			mouse_btn,
			clicks,
			x,
			y,
			..
		} => (mouse_btn, clicks, x, y, true),
		Event::MouseButtonUp {
			mouse_btn,
			clicks,
			x,
			y,
			..
		} => (mouse_btn, clicks, x, y, false),
		_ => return None,
	};
	Some(InputKind::MouseButton {
		button: mouse_button_of(*button)?,
		pressed,
		x: *x,
		y: *y,
		clicks: *clicks,
	})
}

fn mouse_button_of(button: LibraryMouseButton) -> Option<MouseButton> {
	match button {
		LibraryMouseButton::Left => Some(MouseButton::Left),
		LibraryMouseButton::Middle => Some(MouseButton::Middle),
		LibraryMouseButton::Right => Some(MouseButton::Right),
		LibraryMouseButton::X1 => Some(MouseButton::Extra1),
		LibraryMouseButton::X2 => Some(MouseButton::Extra2),
		LibraryMouseButton::Unknown => None,
	}
}

/// A flipped wheel (natural scrolling) reports the opposite sign; the event says "away from the user" either way.
fn convert_wheel(
	x: f32,
	y: f32,
	direction: &MouseWheelDirection,
) -> InputKind {
	let sign = match direction {
		MouseWheelDirection::Flipped => -1.0,
		_ => 1.0,
	};
	InputKind::MouseWheel {
		horizontal: x * sign,
		vertical: y * sign,
	}
}

fn convert_gamepad(event: &Event) -> Option<InputKind> {
	match event {
		Event::GamepadAdded {
			which,
			..
		} => Some(InputKind::GamepadAdded {
			controller: ControllerId(which.raw()),
		}),
		Event::GamepadRemoved {
			which,
			..
		} => Some(InputKind::GamepadRemoved {
			controller: ControllerId(which.raw()),
		}),
		Event::GamepadButtonDown {
			which,
			button,
			..
		} => Some(gamepad_button(*which, *button, true)),
		Event::GamepadButtonUp {
			which,
			button,
			..
		} => Some(gamepad_button(*which, *button, false)),
		Event::GamepadAxisMotion {
			which,
			axis,
			value,
			..
		} => Some(InputKind::GamepadAxis {
			controller: ControllerId(which.raw()),
			axis: axis_of(*axis),
			value: axis_value(*axis, *value),
		}),
		_ => None,
	}
}

fn gamepad_button(
	which: sdl3::joystick::JoystickId,
	button: Button,
	pressed: bool,
) -> InputKind {
	InputKind::GamepadButton {
		controller: ControllerId(which.raw()),
		button: button_of(button),
		pressed,
	}
}

fn button_of(button: Button) -> GamepadButton {
	match button {
		Button::South => GamepadButton::South,
		Button::East => GamepadButton::East,
		Button::West => GamepadButton::West,
		Button::North => GamepadButton::North,
		Button::Back => GamepadButton::Back,
		Button::Guide => GamepadButton::Guide,
		Button::Start => GamepadButton::Start,
		Button::LeftStick => GamepadButton::LeftStick,
		Button::RightStick => GamepadButton::RightStick,
		Button::LeftShoulder => GamepadButton::LeftShoulder,
		Button::RightShoulder => GamepadButton::RightShoulder,
		Button::DPadUp => GamepadButton::DPadUp,
		Button::DPadDown => GamepadButton::DPadDown,
		Button::DPadLeft => GamepadButton::DPadLeft,
		Button::DPadRight => GamepadButton::DPadRight,
		other => GamepadButton::Other(other as i32 as u8),
	}
}

fn axis_of(axis: Axis) -> GamepadAxis {
	match axis {
		Axis::LeftX => GamepadAxis::LeftX,
		Axis::LeftY => GamepadAxis::LeftY,
		Axis::RightX => GamepadAxis::RightX,
		Axis::RightY => GamepadAxis::RightY,
		Axis::TriggerLeft => GamepadAxis::LeftTrigger,
		Axis::TriggerRight => GamepadAxis::RightTrigger,
	}
}

fn axis_value(
	axis: Axis,
	raw: i16,
) -> f32 {
	match axis {
		Axis::TriggerLeft | Axis::TriggerRight => f32::from(raw.max(0)) / TRIGGER_FULL_SCALE,
		_ => (f32::from(raw) / STICK_FULL_SCALE).clamp(-1.0, 1.0),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use sdl3::joystick::JoystickId;
	use sdl3::mouse::MouseState;

	fn key_down(
		scancode: Scancode,
		keymod: Mod,
		repeat: bool,
	) -> Event {
		Event::KeyDown {
			timestamp: 0,
			window_id: 1,
			keycode: None,
			scancode: Some(scancode),
			keymod,
			repeat,
			which: 0,
			raw: 0,
		}
	}

	fn kind_of(event: Event) -> InputKind {
		let converted = convert_event(&event).expect("the event is converted");
		assert_eq!(converted.player, crate::types::player::LocalPlayerId::FIRST);
		converted.kind
	}

	#[test]
	fn wasd_and_the_arrows_are_physical_keys() {
		assert_eq!(key_of(Scancode::W), Key::Letter('W'));
		assert_eq!(key_of(Scancode::Z), Key::Letter('Z'));
		assert_eq!(key_of(Scancode::Left), Key::ArrowLeft);
		assert_eq!(key_of(Scancode::_5), Key::Digit('5'));
		assert_eq!(key_of(Scancode::F12), Key::Function(12));
		assert_eq!(key_of(Scancode::LShift), Key::LeftShift);
	}

	#[test]
	fn a_key_without_a_name_keeps_its_scancode() {
		let key = key_of(Scancode::Pause);
		assert_eq!(key, Key::Other(Scancode::Pause as i32 as u32));
	}

	#[test]
	fn a_key_press_carries_the_scancode_the_repeat_flag_and_the_modifiers() {
		let kind = kind_of(key_down(Scancode::A, Mod::LSHIFTMOD | Mod::RCTRLMOD, true));
		assert_eq!(
			kind,
			InputKind::Key {
				key: Key::Letter('A'),
				scancode: Scancode::A as i32 as u32,
				pressed: true,
				repeat: true,
				modifiers: KeyModifiers {
					shift: true,
					control: true,
					alt: false
				},
			}
		);
	}

	#[test]
	fn a_key_release_is_not_pressed() {
		let event = Event::KeyUp {
			timestamp: 0,
			window_id: 1,
			keycode: None,
			scancode: Some(Scancode::D),
			keymod: Mod::NOMOD,
			repeat: false,
			which: 0,
			raw: 0,
		};
		assert!(matches!(
			kind_of(event),
			InputKind::Key {
				key: Key::Letter('D'),
				pressed: false,
				..
			}
		));
	}

	#[test]
	fn a_key_event_without_a_scancode_is_dropped() {
		let event = Event::KeyDown {
			timestamp: 0,
			window_id: 1,
			keycode: None,
			scancode: None,
			keymod: Mod::NOMOD,
			repeat: false,
			which: 0,
			raw: 0,
		};
		assert_eq!(convert_event(&event), None);
	}

	#[test]
	fn typed_text_passes_through() {
		let event = Event::TextInput {
			timestamp: 0,
			window_id: 1,
			text: "é".to_owned(),
		};
		assert_eq!(kind_of(event), InputKind::Text("é".to_owned()));
	}

	#[test]
	fn mouse_motion_gives_position_and_movement() {
		let event = Event::MouseMotion {
			timestamp: 0,
			window_id: 1,
			which: 0,
			mousestate: MouseState::from_sdl_state(0),
			x: 10.5,
			y: 20.0,
			xrel: -3.0,
			yrel: 4.0,
		};
		assert_eq!(
			kind_of(event),
			InputKind::MouseMove {
				x: 10.5,
				y: 20.0,
				dx: -3.0,
				dy: 4.0
			}
		);
	}

	#[test]
	fn mouse_buttons_down_and_up_with_click_count() {
		let down = Event::MouseButtonDown {
			timestamp: 0,
			window_id: 1,
			which: 0,
			mouse_btn: LibraryMouseButton::Right,
			clicks: 2,
			x: 5.0,
			y: 6.0,
		};
		assert_eq!(
			kind_of(down),
			InputKind::MouseButton {
				button: MouseButton::Right,
				pressed: true,
				x: 5.0,
				y: 6.0,
				clicks: 2
			}
		);
		let up = Event::MouseButtonUp {
			timestamp: 0,
			window_id: 1,
			which: 0,
			mouse_btn: LibraryMouseButton::X1,
			clicks: 1,
			x: 0.0,
			y: 0.0,
		};
		assert!(matches!(
			kind_of(up),
			InputKind::MouseButton {
				button: MouseButton::Extra1,
				pressed: false,
				..
			}
		));
	}

	fn wheel(
		x: f32,
		y: f32,
		direction: MouseWheelDirection,
	) -> Event {
		Event::MouseWheel {
			timestamp: 0,
			window_id: 1,
			which: 0,
			x,
			y,
			direction,
			mouse_x: 0.0,
			mouse_y: 0.0,
			integer_x: 0,
			integer_y: 0,
		}
	}

	#[test]
	fn the_wheel_up_is_positive_and_a_flipped_wheel_is_turned_back() {
		assert_eq!(
			kind_of(wheel(0.0, 1.0, MouseWheelDirection::Normal)),
			InputKind::MouseWheel {
				horizontal: 0.0,
				vertical: 1.0
			}
		);
		assert_eq!(
			kind_of(wheel(0.0, 1.0, MouseWheelDirection::Flipped)),
			InputKind::MouseWheel {
				horizontal: -0.0,
				vertical: -1.0
			}
		);
	}

	fn window_event(win_event: WindowEvent) -> Event {
		Event::Window {
			timestamp: 0,
			window_id: 1,
			win_event,
		}
	}

	#[test]
	fn window_resize_close_and_focus() {
		assert_eq!(
			kind_of(window_event(WindowEvent::PixelSizeChanged(800, 600))),
			InputKind::Resized {
				width: 800,
				height: 600
			}
		);
		assert_eq!(kind_of(window_event(WindowEvent::CloseRequested)), InputKind::CloseRequested);
		assert_eq!(kind_of(window_event(WindowEvent::Exposed)), InputKind::Exposed);
		assert_eq!(
			kind_of(Event::Quit {
				timestamp: 0
			}),
			InputKind::CloseRequested
		);
		assert_eq!(kind_of(window_event(WindowEvent::FocusGained)), InputKind::FocusGained);
		assert_eq!(kind_of(window_event(WindowEvent::FocusLost)), InputKind::FocusLost);
	}

	#[test]
	fn a_negative_size_and_unused_window_events_are_dropped() {
		assert_eq!(convert_event(&window_event(WindowEvent::PixelSizeChanged(-1, 5))), None);
		assert_eq!(convert_event(&window_event(WindowEvent::Moved(1, 2))), None);
	}

	#[test]
	fn gamepad_events_carry_a_stable_controller_id() {
		let which = JoystickId::new(7);
		assert_eq!(
			kind_of(Event::GamepadAdded {
				timestamp: 0,
				which
			}),
			InputKind::GamepadAdded {
				controller: ControllerId(7)
			}
		);
		assert_eq!(
			kind_of(Event::GamepadButtonDown {
				timestamp: 0,
				which,
				button: Button::South
			}),
			InputKind::GamepadButton {
				controller: ControllerId(7),
				button: GamepadButton::South,
				pressed: true
			}
		);
		assert_eq!(
			kind_of(Event::GamepadRemoved {
				timestamp: 0,
				which
			}),
			InputKind::GamepadRemoved {
				controller: ControllerId(7)
			}
		);
	}

	#[test]
	fn sticks_scale_to_minus_one_to_one_and_triggers_to_zero_to_one() {
		let which = JoystickId::new(1);
		let axis_event = |axis, value| Event::GamepadAxisMotion {
			timestamp: 0,
			which,
			axis,
			value,
		};
		let InputKind::GamepadAxis {
			value,
			axis,
			..
		} = kind_of(axis_event(Axis::LeftX, i16::MIN))
		else {
			panic!("not an axis event");
		};
		assert_eq!((axis, value), (GamepadAxis::LeftX, -1.0));
		let InputKind::GamepadAxis {
			value,
			..
		} = kind_of(axis_event(Axis::RightY, i16::MAX))
		else {
			panic!("not an axis event");
		};
		assert!((value - 0.99997).abs() < 1e-4);
		let InputKind::GamepadAxis {
			value,
			axis,
			..
		} = kind_of(axis_event(Axis::TriggerRight, i16::MAX))
		else {
			panic!("not an axis event");
		};
		assert_eq!((axis, value), (GamepadAxis::RightTrigger, 1.0));
	}

	#[test]
	fn events_the_client_does_not_use_are_dropped() {
		assert_eq!(
			convert_event(&Event::ClipboardUpdate {
				timestamp: 0
			}),
			None
		);
	}
}
