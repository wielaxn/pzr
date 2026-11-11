//! The calls the input routing makes on an element's Lua table, and what comes back (spec/ui/input.md I9, I21).

use crate::types::element_id::ElementId;

/// What a call of a callback on an element's table answered (spec/ui/input.md I9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallbackResult {
	/// The element has no table, or the table has no function of that name: nothing was called.
	Missing,
	/// The function ran and answered nothing or something that is not a boolean, or failed with an error.
	Nothing,
	/// The function answered a boolean.
	Answer(bool),
}

impl CallbackResult {
	/// Whether the callback consumed the event: a boolean answer is itself, no answer is `when_nothing`, no callback never consumes.
	pub fn consumed(
		self,
		when_nothing: bool,
	) -> bool {
		match self {
			CallbackResult::Missing => false,
			CallbackResult::Nothing => when_nothing,
			CallbackResult::Answer(answer) => answer,
		}
	}

	/// Whether the answer is the boolean true (the wheel callback counts nothing else, I9).
	pub fn is_true(self) -> bool {
		self == CallbackResult::Answer(true)
	}
}

/// What the input routing calls on an element: its Lua table's callbacks by name, and the few things the engine's own widgets do in place of
/// the generic routine. A call does nothing, and answers [`CallbackResult::Missing`], when the element has no table or the table has no such
/// function; an error inside a callback is the host's to report and counts as no answer.
pub trait InputCallbacks {
	/// Whether the element's table has a function of that name (a function of its class counts, I12).
	fn has(
		&self,
		id: ElementId,
		name: &str,
	) -> bool;

	/// Calls `name(table, arguments...)` on the element's table.
	fn call(
		&self,
		id: ElementId,
		name: &str,
		arguments: &[f64],
	) -> CallbackResult;

	/// The left-down routine of an element that replaces the generic one (the text box, I24); none for every other element.
	fn replaced_left_down(
		&self,
		_id: ElementId,
		_x: f32,
		_y: f32,
	) -> Option<bool> {
		None
	}

	/// Whether the element's left-up routine answers true whatever the generic routine found (the text box, I24).
	fn always_consumes_left_up(
		&self,
		_id: ElementId,
	) -> bool {
		false
	}
}

/// The names of the table callbacks the routing calls.
pub mod names {
	pub const FOCUS: &str = "onFocus";
	pub const MOUSE_DOWN: &str = "onMouseDown";
	pub const MOUSE_DOWN_OUTSIDE: &str = "onMouseDownOutside";
	pub const MOUSE_UP: &str = "onMouseUp";
	pub const MOUSE_UP_OUTSIDE: &str = "onMouseUpOutside";
	pub const DOUBLE_CLICK: &str = "onMouseDoubleClick";
	pub const RIGHT_MOUSE_DOWN: &str = "onRightMouseDown";
	pub const RIGHT_MOUSE_DOWN_OUTSIDE: &str = "onRightMouseDownOutside";
	pub const RIGHT_MOUSE_UP: &str = "onRightMouseUp";
	pub const RIGHT_MOUSE_UP_OUTSIDE: &str = "onRightMouseUpOutside";
	pub const MOUSE_BUTTON_DOWN: &str = "onMouseButtonDown";
	pub const MOUSE_MOVE: &str = "onMouseMove";
	pub const MOUSE_MOVE_OUTSIDE: &str = "onMouseMoveOutside";
	pub const MOUSE_WHEEL: &str = "onMouseWheel";
	pub const KEY_PRESS: &str = "onKeyPress";
	pub const KEY_REPEAT: &str = "onKeyRepeat";
	pub const KEY_RELEASE: &str = "onKeyRelease";
	pub const KEY_CONSUMED: &str = "isKeyConsumed";
}
