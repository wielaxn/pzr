//! The Lua class `zombie.input.Mouse`: the pointer and its buttons as the frame sampled them (spec/ui/input.md I2, I2b, I11; the pointer flag
//! spec/ui/windows-and-widgets.md W6).

use std::rc::Rc;

use pz_lua::{ClassDef, Constant, Return};
use pz_ui::{MOUSE_BUTTON_COUNT, MOUSE_KEY_BASE, MouseState};

use crate::classes::globals::input_globals::place_pointer;
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, INT};

pub const LONG_NAME: &str = "zombie.input.Mouse";
const CLASS_NAME: &str = "Mouse";
const LEFT: usize = 0;
const RIGHT: usize = 1;
const MIDDLE: usize = 2;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

fn button(c: &Cx<'_, '_, ClientState>) -> usize {
	c.int(0).max(0) as usize
}

/// A getter of a button state for one fixed button.
fn fixed(
	class: StateClass<ClientState>,
	name: &str,
	button: usize,
	read: fn(&pz_ui::MouseState, usize) -> bool,
) -> StateClass<ClientState> {
	class.static_fn(name, &[], "boolean", move |c| Ok(Return::Bool(read(&c.state.mouse(), button))))
}

fn is_up(
	mouse: &pz_ui::MouseState,
	button: usize,
) -> bool {
	!mouse.is_down(button)
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let key_code = |button: usize| Constant::Number(f64::from(MouseState::key_code_of(button)));
	let mut class = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constant("LMB", key_code(LEFT))
		.constant("RMB", key_code(RIGHT))
		.constant("MMB", key_code(MIDDLE))
		.constant("BTN_OFFSET", Constant::Number(f64::from(MOUSE_KEY_BASE)));
	for button in 0..MOUSE_BUTTON_COUNT + 3 {
		class = class.constant(&format!("BTN_{button}"), key_code(button));
	}
	for (name, which) in [("Left", LEFT), ("Right", RIGHT), ("Middle", MIDDLE)] {
		class = fixed(class, &format!("is{name}Down"), which, pz_ui::MouseState::is_down);
		class = fixed(class, &format!("is{name}Up"), which, is_up);
		class = fixed(class, &format!("is{name}Pressed"), which, pz_ui::MouseState::is_pressed);
		class = fixed(class, &format!("is{name}Released"), which, pz_ui::MouseState::is_released);
	}
	class
		.static_fn("getX", &[], "int", |c| Ok(Return::Int(c.state.pointer.get().0 as i64)))
		.static_fn("getY", &[], "int", |c| Ok(Return::Int(c.state.pointer.get().1 as i64)))
		.static_fn("getXA", &[], "int", |c| Ok(Return::Int(c.state.pointer.get().0 as i64)))
		.static_fn("getYA", &[], "int", |c| Ok(Return::Int(c.state.pointer.get().1 as i64)))
		.static_fn("setXY", &[INT, INT], "void", |c| {
			place_pointer(c.state, c.int(0) as f32, c.int(1) as f32);
			nothing()
		})
		.static_fn("isButtonDown", &[INT], "boolean", |c| {
			Ok(Return::Bool(c.state.mouse().is_down(button(c))))
		})
		.static_fn("isButtonDownUICheck", &[INT], "boolean", |c| {
			Ok(Return::Bool(c.state.key_state(
				i32::from(MOUSE_KEY_BASE) + button(c) as i32,
				crate::support::client::key_queries::Moment::Now,
			)))
		})
		.static_fn("isButtonPressed", &[INT], "boolean", |c| {
			Ok(Return::Bool(c.state.mouse().is_pressed(button(c))))
		})
		.static_fn("isButtonReleased", &[INT], "boolean", |c| {
			Ok(Return::Bool(c.state.mouse().is_released(button(c))))
		})
		.static_fn("wasButtonDown", &[INT], "boolean", |c| {
			Ok(Return::Bool(c.state.mouse().was_down(button(c))))
		})
		.static_fn("isRightDelay", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.mouse().right_button_delay_passed(c.state.now_ms.get())))
		})
		.static_fn("UIBlockButtonDown", &[INT], "void", |c| {
			c.state.input.mouse.borrow_mut().block_for_game(button(c));
			nothing()
		})
		.static_fn("getWheelState", &[], "int", |c| {
			Ok(Return::Int(i64::from(c.state.mouse().wheel())))
		})
		.static_fn("getButtonCount", &[], "int", |_| Ok(Return::Int(MOUSE_BUTTON_COUNT as i64)))
		.static_fn("setCursorVisible", &[BOOLEAN], "void", |c| {
			c.state.input.cursor_visible.set(c.bool(0));
			nothing()
		})
		.static_fn("isCursorVisible", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.input.cursor_visible.get()))
		})
		.build()
}
