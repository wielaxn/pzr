//! The whole mouse pass of a frame (spec/ui/input.md I3, I10, I11, I14, I16): the buttons, the wheel and the movement are routed through the root
//! list, and the Lua events that follow what the interface did not take are listed.

use super::mouse_state::{MOUSE_BUTTON_COUNT, MouseState};
use super::pointer_move::route_move;
use super::root_pass::{OverTest, over_test, route_press, route_release};
use super::routing::Routing;
use super::wheel::route_wheel;

/// The Lua events the mouse pass fires, by name.
pub mod events {
	pub const MOUSE_DOWN: &str = "OnMouseDown";
	pub const MOUSE_UP: &str = "OnMouseUp";
	pub const MOUSE_MOVE: &str = "OnMouseMove";
	pub const MOUSE_WHEEL: &str = "OnMouseWheel";
	pub const RIGHT_MOUSE_DOWN: &str = "OnRightMouseDown";
	pub const RIGHT_MOUSE_UP: &str = "OnRightMouseUp";
	pub const KEY_START_PRESSED: &str = "OnKeyStartPressed";
	pub const KEY_PRESSED: &str = "OnKeyPressed";
	pub const KEY_KEEP_PRESSED: &str = "OnKeyKeepPressed";
}

/// One Lua event to fire, with its numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct UiEvent {
	pub name: &'static str,
	pub arguments: Vec<f64>,
}

impl UiEvent {
	fn new(
		name: &'static str,
		arguments: &[f64],
	) -> UiEvent {
		UiEvent {
			name,
			arguments: arguments.to_vec(),
		}
	}
}

/// What the interface took of the mouse this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MouseConsumed {
	pub left: bool,
	pub right: bool,
	/// An element took the turn of the wheel this frame: the game's camera does not zoom by it.
	pub wheel: bool,
	/// The pointer is over a visible element (I4), whether or not the element took anything.
	pub over_element: bool,
}

/// Routes the frame's mouse input and returns the events to fire after it, in order. `before_left_press` runs when the left button went down,
/// before anything else is routed (the active text box lets go of its focus, I23). `first_player_exists` says whether the game world has a first
/// player, which `OnMouseMove` needs.
pub fn route_mouse(
	routing: &Routing<'_>,
	mouse: &mut MouseState,
	first_player_exists: bool,
	before_left_press: &mut dyn FnMut(),
) -> (Vec<UiEvent>, MouseConsumed) {
	let mut events = Vec::new();
	let mut consumed = MouseConsumed::default();
	for button in 0..MOUSE_BUTTON_COUNT {
		if mouse.is_pressed(button) {
			if button == 0 {
				before_left_press();
			}
			let taken = route_press(routing, button);
			note_consumed(&mut consumed, button, taken);
			if taken {
				mouse.block_for_game(button);
			}
		}
		if mouse.is_released(button) {
			let taken = route_release(routing, button);
			note_consumed(&mut consumed, button, taken);
		}
	}
	let pointer = mouse.pointer();
	if right_is_held(mouse) && any_root_is_over(routing) {
		consumed.right = true;
	}
	for button in 0..MOUSE_BUTTON_COUNT {
		button_events(&mut events, mouse, button, consumed, routing.now_ms);
	}
	consumed.wheel = wheel_events(routing, mouse, &mut events);
	consumed.over_element = any_root_is_over(routing);
	if pointer != mouse.last_pointer() && route_move(routing, delta(mouse)) {
		return (events, consumed);
	}
	if first_player_exists {
		events.push(UiEvent::new(
			events::MOUSE_MOVE,
			&[
				f64::from(pointer.0),
				f64::from(pointer.1),
				f64::from(pointer.0),
				f64::from(pointer.1),
			],
		));
	}
	(events, consumed)
}

fn delta(mouse: &MouseState) -> (f32, f32) {
	let (x, y) = mouse.pointer();
	let (last_x, last_y) = mouse.last_pointer();
	(x - last_x, y - last_y)
}

fn note_consumed(
	consumed: &mut MouseConsumed,
	button: usize,
	taken: bool,
) {
	match button {
		0 => consumed.left = taken,
		1 => consumed.right = taken,
		_ => {}
	}
}

fn right_is_held(mouse: &MouseState) -> bool {
	mouse.is_held(1)
}

/// Whether any root element would answer "over" to the pointer (I4).
fn any_root_is_over(routing: &Routing<'_>) -> bool {
	let roots = routing.tree.borrow().roots().to_vec();
	roots.into_iter().any(|root| over_test(routing, root) == OverTest::Over)
}

/// The events one button gives this frame (I10, I11).
fn button_events(
	events: &mut Vec<UiEvent>,
	mouse: &MouseState,
	button: usize,
	consumed: MouseConsumed,
	now_ms: f64,
) {
	let code = f64::from(MouseState::key_code_of(button));
	let (x, y) = mouse.pointer();
	let at = [f64::from(x), f64::from(y)];
	match button {
		0 => left_events(events, mouse, consumed.left, code, at),
		1 => right_events(events, mouse, consumed.right, code, at, now_ms),
		_ => other_events(events, mouse, button, code),
	}
}

fn left_events(
	events: &mut Vec<UiEvent>,
	mouse: &MouseState,
	consumed: bool,
	code: f64,
	at: [f64; 2],
) {
	if mouse.is_pressed(0) && !consumed {
		events.push(UiEvent::new(events::MOUSE_DOWN, &at));
		events.push(UiEvent::new(events::KEY_START_PRESSED, &[code]));
		events.push(UiEvent::new(events::KEY_PRESSED, &[code]));
	}
	if mouse.is_released(0) && !consumed {
		events.push(UiEvent::new(events::MOUSE_UP, &at));
	}
	if mouse.is_held(0) {
		events.push(UiEvent::new(events::KEY_KEEP_PRESSED, &[code]));
	}
}

fn right_events(
	events: &mut Vec<UiEvent>,
	mouse: &MouseState,
	consumed: bool,
	code: f64,
	at: [f64; 2],
	now_ms: f64,
) {
	if mouse.is_pressed(1) && !consumed {
		events.push(UiEvent::new(events::RIGHT_MOUSE_DOWN, &at));
	}
	if mouse.is_released(1) && !consumed {
		events.push(UiEvent::new(events::RIGHT_MOUSE_UP, &at));
	}
	if mouse.is_held(1) && !consumed {
		events.push(UiEvent::new(events::KEY_KEEP_PRESSED, &[code]));
	}
	let delayed = mouse.right_button_delay_passed(now_ms) && !mouse.is_blocked_for_game(1);
	if mouse.is_down(1) && delayed && !consumed {
		events.push(UiEvent::new(events::KEY_START_PRESSED, &[code]));
		events.push(UiEvent::new(events::KEY_PRESSED, &[code]));
	}
}

fn other_events(
	events: &mut Vec<UiEvent>,
	mouse: &MouseState,
	button: usize,
	code: f64,
) {
	if mouse.is_pressed(button) {
		events.push(UiEvent::new(events::KEY_START_PRESSED, &[code]));
		events.push(UiEvent::new(events::KEY_PRESSED, &[code]));
	}
	if mouse.is_held(button) {
		events.push(UiEvent::new(events::KEY_KEEP_PRESSED, &[code]));
	}
}

/// The wheel (I16): offered to the elements, and `OnMouseWheel` fires whatever they did.
fn wheel_events(
	routing: &Routing<'_>,
	mouse: &MouseState,
	events: &mut Vec<UiEvent>,
) -> bool {
	let wheel = mouse.wheel();
	if wheel == 0 {
		return false;
	}
	let taken = route_wheel(routing, wheel);
	events.push(UiEvent::new(events::MOUSE_WHEEL, &[f64::from(wheel)]));
	taken
}
