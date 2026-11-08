//! Physical inputs: keys named by where they sit, mouse buttons and motions, gamepad buttons and axes.

use crate::types::device::{DEVICE_ID_KEYBOARD, DEVICE_ID_MOUSE, DeviceId};

/// One physical input. The order of the values is their number, which the hash of a chord uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PhysicalKey {
	KeyEscape,
	KeyPrintScreen,
	KeyScrollLock,
	KeyPause,
	KeyContextMenu,
	KeyF1,
	KeyF2,
	KeyF3,
	KeyF4,
	KeyF5,
	KeyF6,
	KeyF7,
	KeyF8,
	KeyF9,
	KeyF10,
	KeyF11,
	KeyF12,
	KeyBackquote,
	KeyDigit1,
	KeyDigit2,
	KeyDigit3,
	KeyDigit4,
	KeyDigit5,
	KeyDigit6,
	KeyDigit7,
	KeyDigit8,
	KeyDigit9,
	KeyDigit0,
	KeyMinus,
	KeyEqual,
	KeyBackspace,
	KeyTab,
	KeyQ,
	KeyW,
	KeyE,
	KeyR,
	KeyT,
	KeyY,
	KeyU,
	KeyI,
	KeyO,
	KeyP,
	KeyBracketLeft,
	KeyBracketRight,
	KeyBackslash,
	KeyCapsLock,
	KeyA,
	KeyS,
	KeyD,
	KeyF,
	KeyG,
	KeyH,
	KeyJ,
	KeyK,
	KeyL,
	KeySemicolon,
	KeyQuote,
	KeyEnter,
	KeyShiftLeft,
	KeyZ,
	KeyX,
	KeyC,
	KeyV,
	KeyB,
	KeyN,
	KeyM,
	KeyComma,
	KeyPeriod,
	KeySlash,
	KeyShiftRight,
	KeyInsert,
	KeyHome,
	KeyPageUp,
	KeyDelete,
	KeyEnd,
	KeyPageDown,
	KeyControlLeft,
	KeyAltLeft,
	KeySpace,
	KeyAltRight,
	KeyControlRight,
	KeyNumLock,
	KeyNumpad0,
	KeyNumpad1,
	KeyNumpad2,
	KeyNumpad3,
	KeyNumpad4,
	KeyNumpad5,
	KeyNumpad6,
	KeyNumpad7,
	KeyNumpad8,
	KeyNumpad9,
	KeyNumpadAdd,
	KeyNumpadSubtract,
	KeyNumpadMultiply,
	KeyNumpadDivide,
	KeyNumpadDecimal,
	KeyNumpadEnter,
	KeyArrowUp,
	KeyArrowLeft,
	KeyArrowDown,
	KeyArrowRight,
	KeyMediaPlayPause,
	KeyMediaStop,
	KeyMediaNextTrack,
	KeyMediaPreviousTrack,
	MouseButtonLeft,
	MouseButtonMiddle,
	MouseButtonRight,
	MouseButtonBack,
	MouseButtonForward,
	MouseMoveX,
	MouseMoveY,
	MouseWheelX,
	MouseWheelY,
	MousePositionX,
	MousePositionY,
	GamepadButtonSouth,
	GamepadButtonEast,
	GamepadButtonWest,
	GamepadButtonNorth,
	GamepadLeftBumper,
	GamepadRightBumper,
	GamepadLeftTriggerButton,
	GamepadRightTriggerButton,
	GamepadSelect,
	GamepadStart,
	GamepadLeftStickPress,
	GamepadRightStickPress,
	GamepadDpadUp,
	GamepadDpadDown,
	GamepadDpadLeft,
	GamepadDpadRight,
	GamepadLeftStickX,
	GamepadLeftStickY,
	GamepadRightStickX,
	GamepadRightStickY,
	GamepadLeftTrigger,
	GamepadRightTrigger,
}

/// Keys held together.
pub type Chord = Vec<PhysicalKey>;

impl PhysicalKey {
	/// Whether this input is a relative one: it reports how far something moved since the last event, not where it is.
	pub fn is_relative(self) -> bool {
		matches!(
			self,
			PhysicalKey::MouseMoveX
				| PhysicalKey::MouseMoveY
				| PhysicalKey::MouseWheelX
				| PhysicalKey::MouseWheelY
		)
	}

	/// The logical device a key or a mouse input belongs to; `None` for gamepad inputs, which belong to the pad that sent them.
	pub fn fixed_device(self) -> Option<DeviceId> {
		if self >= PhysicalKey::GamepadButtonSouth {
			None
		} else if self >= PhysicalKey::MouseButtonLeft {
			Some(DEVICE_ID_MOUSE)
		} else {
			Some(DEVICE_ID_KEYBOARD)
		}
	}
}
