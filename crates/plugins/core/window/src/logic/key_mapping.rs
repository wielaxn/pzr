//! The window library's scancodes, mouse buttons and gamepad inputs to the input plugin's physical inputs.

use crate::types::event::{GamepadAxis, GamepadButton, MouseButton};
use pz_input::PhysicalKey;

/// The physical key of a scancode as an event carries it; `None` for a key the key table has no row for. The table is the input
/// plugin's (`pz_input::KEY_TABLE`): the scancode numbers are SDL's.
pub fn physical_key_of_scancode(scancode: u32) -> Option<PhysicalKey> {
	pz_input::physical_key_of_sdl_scancode(scancode)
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
	use sdl3::keyboard::Scancode;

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
	fn the_keys_the_stock_can_bind_are_scancodes_of_the_window_library() {
		for row in pz_input::KEY_TABLE {
			let Some(number) = row.sdl_scancode else {
				continue;
			};
			let scancode = Scancode::from_i32(i32::from(number));
			assert!(scancode.is_some(), "{row:?} is no scancode of the window library");
		}
	}

	#[test]
	fn the_scancodes_of_the_library_find_the_keys_that_were_unnamed_before() {
		let keys = [
			(Scancode::F13, PhysicalKey::KeyF13),
			(Scancode::F19, PhysicalKey::KeyF19),
			(Scancode::KpEquals, PhysicalKey::KeyNumpadEqual),
			(Scancode::KpComma, PhysicalKey::KeyNumpadComma),
			(Scancode::International2, PhysicalKey::KeyKana),
			(Scancode::International3, PhysicalKey::KeyYen),
			(Scancode::International4, PhysicalKey::KeyConvert),
			(Scancode::International5, PhysicalKey::KeyNoConvert),
			(Scancode::NonUsBackslash, PhysicalKey::KeyIntlBackslash),
			(Scancode::Stop, PhysicalKey::KeyStop),
			(Scancode::Clear, PhysicalKey::KeyClear),
			(Scancode::LGui, PhysicalKey::KeyMetaLeft),
			(Scancode::RGui, PhysicalKey::KeyMetaRight),
			(Scancode::Power, PhysicalKey::KeyPower),
			(Scancode::Sleep, PhysicalKey::KeySleep),
			(Scancode::Application, PhysicalKey::KeyContextMenu),
			(Scancode::PrintScreen, PhysicalKey::KeyPrintScreen),
			(Scancode::MediaPlayPause, PhysicalKey::KeyMediaPlayPause),
		];
		for (scancode, key) in keys {
			assert_eq!(physical_key_of_scancode(scancode as i32 as u32), Some(key), "{scancode:?}");
		}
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
