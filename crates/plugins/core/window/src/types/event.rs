//! The typed input events the client reads. Nothing here names the window library.

use crate::types::player::{ControllerId, LocalPlayerId};
use pz_input::PhysicalKey;

/// A mouse button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
	Left,
	Middle,
	Right,
	/// The first extra button (usually "back").
	Extra1,
	/// The second extra button (usually "forward").
	Extra2,
}

/// A gamepad button, named by position so it means the same on every make (south is the bottom face button).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GamepadButton {
	South,
	East,
	West,
	North,
	Back,
	Guide,
	Start,
	LeftStick,
	RightStick,
	LeftShoulder,
	RightShoulder,
	DPadUp,
	DPadDown,
	DPadLeft,
	DPadRight,
	/// Any other button, by the library's number.
	Other(u8),
}

/// A gamepad stick or trigger.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GamepadAxis {
	LeftX,
	LeftY,
	RightX,
	RightY,
	LeftTrigger,
	RightTrigger,
}

/// Which modifier keys were down when a key changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyModifiers {
	pub shift: bool,
	pub control: bool,
	pub alt: bool,
}

/// One thing that happened, for one local player.
#[derive(Debug, Clone, PartialEq)]
pub struct InputEvent {
	/// The local player the event is for; [`LocalPlayerId::FIRST`] unless a controller was given to another player.
	pub player: LocalPlayerId,
	pub kind: InputKind,
}

impl InputEvent {
	/// An event for the first local player.
	pub fn for_first_player(kind: InputKind) -> InputEvent {
		InputEvent {
			player: LocalPlayerId::FIRST,
			kind,
		}
	}
}

/// What happened. Positions and sizes of the window are in pixels of the window's drawing area.
#[derive(Debug, Clone, PartialEq)]
pub enum InputKind {
	/// A key went down (`pressed`) or up. `repeat` is set for the repeats a held key sends.
	Key {
		/// The key of this engine the scancode stands for; none for a key the key table has no row for.
		key: Option<PhysicalKey>,
		scancode: u32,
		pressed: bool,
		repeat: bool,
		modifiers: KeyModifiers,
	},
	/// Typed text, already composed by the keyboard layout (one or more characters).
	Text(String),
	/// The mouse moved to `(x, y)`, by `(dx, dy)` since the last event.
	MouseMove {
		x: f32,
		y: f32,
		dx: f32,
		dy: f32,
	},
	MouseButton {
		button: MouseButton,
		pressed: bool,
		x: f32,
		y: f32,
		/// 1 for a single click, 2 for a double click.
		clicks: u8,
	},
	/// The wheel turned: positive `vertical` is away from the user (scroll up), positive `horizontal` is to the right.
	MouseWheel {
		horizontal: f32,
		vertical: f32,
	},
	/// The window's drawing area has a new size in pixels.
	Resized {
		width: u32,
		height: u32,
	},
	/// The user asked to close the window (or the program was asked to quit).
	CloseRequested,
	/// The window's contents were uncovered or the window was shown again: what it holds has to be put on it once more.
	Exposed,
	FocusGained,
	FocusLost,
	GamepadAdded {
		controller: ControllerId,
	},
	GamepadRemoved {
		controller: ControllerId,
	},
	GamepadButton {
		controller: ControllerId,
		button: GamepadButton,
		pressed: bool,
	},
	/// A stick or trigger moved. `value` is -1 to 1 for sticks and 0 to 1 for triggers.
	GamepadAxis {
		controller: ControllerId,
		axis: GamepadAxis,
		value: f32,
	},
}
