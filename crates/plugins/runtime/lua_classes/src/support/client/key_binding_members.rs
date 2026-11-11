//! The key binding members of `Core` (spec/ui/input.md I28, I29): the table the shipped Lua fills with `addKeyBinding` and reads back with
//! `getKey`.

use pz_lua::Return;
use pz_ui::logic::input::key_codes::{ALT_KEYS, CONTROL_KEYS, SHIFT_KEYS};
use pz_ui::{HeldKeys, KeyBinding};

use super::ClientState;
use super::key_queries::Moment;
use super::state_class::{Cx, StateClass, nothing};
use crate::support::params::{BOOLEAN, INT, TEXT, class};

const KEYBIND_CLASS: &str = "KeybindId";

type Context<'a, 'b> = Cx<'a, 'b, ClientState>;

/// The name of the binding given as text or as a `KeybindId`.
fn name_of(
	c: &Context<'_, '_>,
	index: usize,
) -> String {
	c.text(index).map(str::to_owned).or_else(|| c.constant_text(index)).unwrap_or_default()
}

fn add_binding(c: &Context<'_, '_>) -> Result<Return, pz_lua::Exception> {
	c.state.input.bindings.borrow_mut().add(KeyBinding {
		name: name_of(c, 0),
		key: c.int(1) as i32,
		alt_key: c.int(2) as i32,
		shift: c.bool(3),
		ctrl: c.bool(4),
		alt: c.bool(5),
	});
	nothing()
}

fn is_key(c: &Context<'_, '_>) -> bool {
	let name = name_of(c, 0);
	let mouse_down = |code: i32| c.state.key_state(code, Moment::Now);
	let held = HeldKeys {
		shift: c.state.modifier_down_raw(SHIFT_KEYS),
		ctrl: c.state.modifier_down_raw(CONTROL_KEYS),
		alt: c.state.modifier_down_raw(ALT_KEYS),
		mouse_down: &mouse_down,
	};
	c.state.input.bindings.borrow().is_key(&name, c.int(1) as i32, &held)
}

/// Adds `addKeyBinding`, `reinitKeyMaps`, `getKey`, `getAltKey`, `isKey` and `isAzerty` to a class.
pub fn with_key_binding_members(class_def: StateClass<ClientState>) -> StateClass<ClientState> {
	let keybind = class(KEYBIND_CLASS);
	let adding = [TEXT, INT, INT, BOOLEAN, BOOLEAN, BOOLEAN];
	let adding_id = [keybind.clone(), INT, INT, BOOLEAN, BOOLEAN, BOOLEAN];
	class_def
		.method("addKeyBinding", &adding, "void", add_binding)
		.method("addKeyBinding", &adding_id, "void", add_binding)
		.method("reinitKeyMaps", &[], "void", |c| {
			c.state.input.bindings.borrow_mut().clear();
			nothing()
		})
		.method("getKey", &[TEXT], "int", |c| {
			Ok(Return::Int(i64::from(c.state.input.bindings.borrow().key(&name_of(c, 0)))))
		})
		.method("getKey", std::slice::from_ref(&keybind), "int", |c| {
			Ok(Return::Int(i64::from(c.state.input.bindings.borrow().key(&name_of(c, 0)))))
		})
		.method("getAltKey", &[TEXT], "int", |c| {
			Ok(Return::Int(i64::from(c.state.input.bindings.borrow().alt_key(&name_of(c, 0)))))
		})
		.method("getAltKey", std::slice::from_ref(&keybind), "int", |c| {
			Ok(Return::Int(i64::from(c.state.input.bindings.borrow().alt_key(&name_of(c, 0)))))
		})
		.method("isKey", &[TEXT, INT], "boolean", |c| Ok(Return::Bool(is_key(c))))
		.method("isKey", &[keybind, INT], "boolean", |c| Ok(Return::Bool(is_key(c))))
		// pzr:dev D200 the keyboard layout is taken as the US one, so `isAzerty` is false
		.method("isAzerty", &[], "boolean", |_| Ok(Return::Bool(false)))
}
