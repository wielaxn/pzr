//! The window library's scancodes, mouse buttons and gamepad inputs to the input plugin's physical inputs.

use pz_input::PhysicalKey;
use sdl3::keyboard::Scancode;

use crate::types::event::{GamepadAxis, GamepadButton, MouseButton};

/// The physical key of a scancode as an event carries it; `None` for a key the input plugin has no name for.
pub fn physical_key_of_scancode(scancode: u32) -> Option<PhysicalKey> {
	let scancode = Scancode::from_i32(i32::try_from(scancode).ok()?)?;
	letter_or_digit_key(scancode).or_else(|| function_key(scancode)).or_else(|| other_key(scancode))
}

fn letter_or_digit_key(scancode: Scancode) -> Option<PhysicalKey> {
	Some(match scancode {
		Scancode::A => PhysicalKey::KeyA,
		Scancode::B => PhysicalKey::KeyB,
		Scancode::C => PhysicalKey::KeyC,
		Scancode::D => PhysicalKey::KeyD,
		Scancode::E => PhysicalKey::KeyE,
		Scancode::F => PhysicalKey::KeyF,
		Scancode::G => PhysicalKey::KeyG,
		Scancode::H => PhysicalKey::KeyH,
		Scancode::I => PhysicalKey::KeyI,
		Scancode::J => PhysicalKey::KeyJ,
		Scancode::K => PhysicalKey::KeyK,
		Scancode::L => PhysicalKey::KeyL,
		Scancode::M => PhysicalKey::KeyM,
		Scancode::N => PhysicalKey::KeyN,
		Scancode::O => PhysicalKey::KeyO,
		Scancode::P => PhysicalKey::KeyP,
		Scancode::Q => PhysicalKey::KeyQ,
		Scancode::R => PhysicalKey::KeyR,
		Scancode::S => PhysicalKey::KeyS,
		Scancode::T => PhysicalKey::KeyT,
		Scancode::U => PhysicalKey::KeyU,
		Scancode::V => PhysicalKey::KeyV,
		Scancode::W => PhysicalKey::KeyW,
		Scancode::X => PhysicalKey::KeyX,
		Scancode::Y => PhysicalKey::KeyY,
		Scancode::Z => PhysicalKey::KeyZ,
		Scancode::_1 => PhysicalKey::KeyDigit1,
		Scancode::_2 => PhysicalKey::KeyDigit2,
		Scancode::_3 => PhysicalKey::KeyDigit3,
		Scancode::_4 => PhysicalKey::KeyDigit4,
		Scancode::_5 => PhysicalKey::KeyDigit5,
		Scancode::_6 => PhysicalKey::KeyDigit6,
		Scancode::_7 => PhysicalKey::KeyDigit7,
		Scancode::_8 => PhysicalKey::KeyDigit8,
		Scancode::_9 => PhysicalKey::KeyDigit9,
		Scancode::_0 => PhysicalKey::KeyDigit0,
		_ => return None,
	})
}

fn function_key(scancode: Scancode) -> Option<PhysicalKey> {
	Some(match scancode {
		Scancode::F1 => PhysicalKey::KeyF1,
		Scancode::F2 => PhysicalKey::KeyF2,
		Scancode::F3 => PhysicalKey::KeyF3,
		Scancode::F4 => PhysicalKey::KeyF4,
		Scancode::F5 => PhysicalKey::KeyF5,
		Scancode::F6 => PhysicalKey::KeyF6,
		Scancode::F7 => PhysicalKey::KeyF7,
		Scancode::F8 => PhysicalKey::KeyF8,
		Scancode::F9 => PhysicalKey::KeyF9,
		Scancode::F10 => PhysicalKey::KeyF10,
		Scancode::F11 => PhysicalKey::KeyF11,
		Scancode::F12 => PhysicalKey::KeyF12,
		_ => return None,
	})
}

fn other_key(scancode: Scancode) -> Option<PhysicalKey> {
	Some(match scancode {
		Scancode::Escape => PhysicalKey::KeyEscape,
		Scancode::PrintScreen => PhysicalKey::KeyPrintScreen,
		Scancode::ScrollLock => PhysicalKey::KeyScrollLock,
		Scancode::Pause => PhysicalKey::KeyPause,
		Scancode::Application => PhysicalKey::KeyContextMenu,
		Scancode::Grave => PhysicalKey::KeyBackquote,
		Scancode::Minus => PhysicalKey::KeyMinus,
		Scancode::Equals => PhysicalKey::KeyEqual,
		Scancode::Backspace => PhysicalKey::KeyBackspace,
		Scancode::Tab => PhysicalKey::KeyTab,
		Scancode::LeftBracket => PhysicalKey::KeyBracketLeft,
		Scancode::RightBracket => PhysicalKey::KeyBracketRight,
		Scancode::Backslash => PhysicalKey::KeyBackslash,
		Scancode::CapsLock => PhysicalKey::KeyCapsLock,
		Scancode::Semicolon => PhysicalKey::KeySemicolon,
		Scancode::Apostrophe => PhysicalKey::KeyQuote,
		Scancode::Return => PhysicalKey::KeyEnter,
		Scancode::LShift => PhysicalKey::KeyShiftLeft,
		Scancode::Comma => PhysicalKey::KeyComma,
		Scancode::Period => PhysicalKey::KeyPeriod,
		Scancode::Slash => PhysicalKey::KeySlash,
		Scancode::RShift => PhysicalKey::KeyShiftRight,
		Scancode::Insert => PhysicalKey::KeyInsert,
		Scancode::Home => PhysicalKey::KeyHome,
		Scancode::PageUp => PhysicalKey::KeyPageUp,
		Scancode::Delete => PhysicalKey::KeyDelete,
		Scancode::End => PhysicalKey::KeyEnd,
		Scancode::PageDown => PhysicalKey::KeyPageDown,
		Scancode::LCtrl => PhysicalKey::KeyControlLeft,
		Scancode::LAlt => PhysicalKey::KeyAltLeft,
		Scancode::Space => PhysicalKey::KeySpace,
		Scancode::RAlt => PhysicalKey::KeyAltRight,
		Scancode::RCtrl => PhysicalKey::KeyControlRight,
		Scancode::Up => PhysicalKey::KeyArrowUp,
		Scancode::Left => PhysicalKey::KeyArrowLeft,
		Scancode::Down => PhysicalKey::KeyArrowDown,
		Scancode::Right => PhysicalKey::KeyArrowRight,
		Scancode::MediaPlayPause => PhysicalKey::KeyMediaPlayPause,
		Scancode::MediaStop => PhysicalKey::KeyMediaStop,
		Scancode::MediaNextTrack => PhysicalKey::KeyMediaNextTrack,
		Scancode::MediaPreviousTrack => PhysicalKey::KeyMediaPreviousTrack,
		other => return numpad_key(other),
	})
}

fn numpad_key(scancode: Scancode) -> Option<PhysicalKey> {
	Some(match scancode {
		Scancode::NumLockClear => PhysicalKey::KeyNumLock,
		Scancode::Kp0 => PhysicalKey::KeyNumpad0,
		Scancode::Kp1 => PhysicalKey::KeyNumpad1,
		Scancode::Kp2 => PhysicalKey::KeyNumpad2,
		Scancode::Kp3 => PhysicalKey::KeyNumpad3,
		Scancode::Kp4 => PhysicalKey::KeyNumpad4,
		Scancode::Kp5 => PhysicalKey::KeyNumpad5,
		Scancode::Kp6 => PhysicalKey::KeyNumpad6,
		Scancode::Kp7 => PhysicalKey::KeyNumpad7,
		Scancode::Kp8 => PhysicalKey::KeyNumpad8,
		Scancode::Kp9 => PhysicalKey::KeyNumpad9,
		Scancode::KpPlus => PhysicalKey::KeyNumpadAdd,
		Scancode::KpMinus => PhysicalKey::KeyNumpadSubtract,
		Scancode::KpMultiply => PhysicalKey::KeyNumpadMultiply,
		Scancode::KpDivide => PhysicalKey::KeyNumpadDivide,
		Scancode::KpPeriod => PhysicalKey::KeyNumpadDecimal,
		Scancode::KpEnter => PhysicalKey::KeyNumpadEnter,
		_ => return None,
	})
}

/// The physical input of a mouse button.
pub fn physical_key_of_mouse_button(button: MouseButton) -> PhysicalKey {
	match button {
		MouseButton::Left => PhysicalKey::MouseButtonLeft,
		MouseButton::Middle => PhysicalKey::MouseButtonMiddle,
		MouseButton::Right => PhysicalKey::MouseButtonRight,
		MouseButton::Extra1 => PhysicalKey::MouseButtonBack,
		MouseButton::Extra2 => PhysicalKey::MouseButtonForward,
	}
}

/// The physical input of a gamepad button; `None` for a button without a name.
pub fn physical_key_of_gamepad_button(button: GamepadButton) -> Option<PhysicalKey> {
	Some(match button {
		GamepadButton::South => PhysicalKey::GamepadButtonSouth,
		GamepadButton::East => PhysicalKey::GamepadButtonEast,
		GamepadButton::West => PhysicalKey::GamepadButtonWest,
		GamepadButton::North => PhysicalKey::GamepadButtonNorth,
		GamepadButton::Back => PhysicalKey::GamepadSelect,
		GamepadButton::Start => PhysicalKey::GamepadStart,
		GamepadButton::LeftStick => PhysicalKey::GamepadLeftStickPress,
		GamepadButton::RightStick => PhysicalKey::GamepadRightStickPress,
		GamepadButton::LeftShoulder => PhysicalKey::GamepadLeftBumper,
		GamepadButton::RightShoulder => PhysicalKey::GamepadRightBumper,
		GamepadButton::DPadUp => PhysicalKey::GamepadDpadUp,
		GamepadButton::DPadDown => PhysicalKey::GamepadDpadDown,
		GamepadButton::DPadLeft => PhysicalKey::GamepadDpadLeft,
		GamepadButton::DPadRight => PhysicalKey::GamepadDpadRight,
		GamepadButton::Guide | GamepadButton::Other(_) => return None,
	})
}

/// The physical input of a stick or trigger.
pub fn physical_key_of_gamepad_axis(axis: GamepadAxis) -> PhysicalKey {
	match axis {
		GamepadAxis::LeftX => PhysicalKey::GamepadLeftStickX,
		GamepadAxis::LeftY => PhysicalKey::GamepadLeftStickY,
		GamepadAxis::RightX => PhysicalKey::GamepadRightStickX,
		GamepadAxis::RightY => PhysicalKey::GamepadRightStickY,
		GamepadAxis::LeftTrigger => PhysicalKey::GamepadLeftTrigger,
		GamepadAxis::RightTrigger => PhysicalKey::GamepadRightTrigger,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn letters_and_arrows_have_physical_keys() {
		assert_eq!(physical_key_of_scancode(Scancode::W as i32 as u32), Some(PhysicalKey::KeyW));
		assert_eq!(
			physical_key_of_scancode(Scancode::Left as i32 as u32),
			Some(PhysicalKey::KeyArrowLeft)
		);
		assert_eq!(
			physical_key_of_scancode(Scancode::KpPlus as i32 as u32),
			Some(PhysicalKey::KeyNumpadAdd)
		);
	}

	#[test]
	fn a_key_without_a_name_has_none() {
		assert_eq!(physical_key_of_scancode(Scancode::Help as i32 as u32), None);
		assert_eq!(physical_key_of_scancode(u32::MAX), None);
	}

	#[test]
	fn the_mouse_extras_are_back_and_forward() {
		assert_eq!(physical_key_of_mouse_button(MouseButton::Extra1), PhysicalKey::MouseButtonBack);
		assert_eq!(
			physical_key_of_mouse_button(MouseButton::Extra2),
			PhysicalKey::MouseButtonForward
		);
	}

	#[test]
	fn a_guide_button_has_no_physical_input() {
		assert_eq!(physical_key_of_gamepad_button(GamepadButton::Guide), None);
		assert_eq!(
			physical_key_of_gamepad_button(GamepadButton::DPadLeft),
			Some(PhysicalKey::GamepadDpadLeft)
		);
	}

	#[test]
	fn sticks_and_triggers_are_axes() {
		assert_eq!(
			physical_key_of_gamepad_axis(GamepadAxis::RightTrigger),
			PhysicalKey::GamepadRightTrigger
		);
	}
}
