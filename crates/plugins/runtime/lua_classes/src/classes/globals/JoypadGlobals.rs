//! The global functions of the controller slots: whether one is connected, its buttons, sticks and triggers (spec/ui/joypad.md J1 to J12). The
//! navigation of the interface by controller is the shipped Lua's; the engine answers these from the snapshot the host gave. With no controller
//! every slot is empty and every value is at rest.

use std::rc::Rc;

use pz_input::{
	AIMING_STICK, JoypadSnapshot, MOVEMENT_STICK, dpad_from_hat, stick_values, trigger_value,
};
use pz_lua::{MethodDef, Return};

use crate::support::client::input_state::{CONTROLLER_SLOTS, EMPTY_SLOT_TEXT};
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{DOUBLE, INT};

/// The standard layout's button numbers (J1).
const BUTTON_LEFT_STICK: usize = 9;
const BUTTON_RIGHT_STICK: usize = 10;
const LEFT_TRIGGER_AXIS: usize = 4;
const RIGHT_TRIGGER_AXIS: usize = 5;

// pzr:dev D201 no controller is connected to the interface: the slots stay empty until a host fills them
pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	functions_over(host.client())
}

/// The snapshot of the slot a call names, when the slot exists and has a controller.
fn snapshot(c: &Cx<'_, '_, ClientState>) -> Option<JoypadSnapshot> {
	let slot = usize::try_from(c.int(0)).ok().filter(|&slot| slot < CONTROLLER_SLOTS)?;
	let joypads = c.state.input.joypads.borrow();
	Some(joypads[slot].snapshot.clone()).filter(|snapshot| snapshot.connected)
}

/// A function answering one boolean read from the snapshot, false for a slot with no controller.
fn flag(
	def: StateClass<ClientState>,
	name: &str,
	read: fn(&JoypadSnapshot) -> bool,
) -> StateClass<ClientState> {
	def.static_fn(name, &[INT], "boolean", move |c| {
		Ok(Return::Bool(snapshot(c).is_some_and(|s| read(&s))))
	})
}

/// A function answering one number read from the snapshot, 0 for a slot with no controller.
fn number(
	def: StateClass<ClientState>,
	name: &str,
	read: fn(&JoypadSnapshot) -> f32,
) -> StateClass<ClientState> {
	def.static_fn(name, &[INT], "float", move |c| {
		Ok(Return::Float(snapshot(c).map_or(0.0, |s| read(&s))))
	})
}

pub fn functions_over(client: &SharedClient) -> Vec<MethodDef> {
	let def = StateClass::<ClientState>::new(client, "JoypadGlobals", "JoypadGlobals")
		.static_fn("getControllerCount", &[], "int", |_| Ok(Return::Int(CONTROLLER_SLOTS as i64)))
		.static_fn("isControllerConnected", &[INT], "boolean", |c| {
			Ok(Return::Bool(snapshot(c).is_some()))
		})
		.static_fn("isJoypadConnected", &[INT], "boolean", |c| {
			Ok(Return::Bool(snapshot(c).is_some()))
		})
		.static_fn("getButtonCount", &[INT], "int", |c| {
			Ok(Return::Int(snapshot(c).map_or(0, |s| s.buttons.len() as i64)))
		})
		.static_fn("getControllerGUID", &[INT], "String", |c| Ok(Return::Text(slot_text(c, true))))
		.static_fn("getControllerName", &[INT], "String", |c| Ok(Return::Text(slot_text(c, false))))
		.static_fn("getControllerAxisValue", &[INT, INT], "float", |c| {
			let at = usize::try_from(c.int(1)).ok();
			let value = snapshot(c).and_then(|s| at.and_then(|at| s.axes.get(at).copied()));
			Ok(Return::Float(value.unwrap_or(0.0)))
		})
		.static_fn("getControllerDeadZone", &[INT, INT], "float", |c| {
			let at = usize::try_from(c.int(1)).ok();
			let zone = snapshot(c).and_then(|s| at.and_then(|at| s.dead_zones.get(at).copied()));
			Ok(Return::Float(zone.unwrap_or(0.0)))
		})
		.static_fn("setControllerDeadZone", &[INT, INT, DOUBLE], "void", |c| {
			set_dead_zone(c);
			nothing()
		})
		.static_fn("wasMouseActiveMoreRecentlyThanJoypad", &[], "boolean", |_| {
			Ok(Return::Bool(true))
		});
	let def = number(def, "getControllerPovX", |s| s.pov.0);
	let def = number(def, "getControllerPovY", |s| s.pov.1);
	let def = flag(def, "isJoypadUp", |s| dpad_from_hat(s).0);
	let def = flag(def, "isJoypadDown", |s| dpad_from_hat(s).1);
	let def = flag(def, "isJoypadLeft", |s| dpad_from_hat(s).2);
	let def = flag(def, "isJoypadRight", |s| dpad_from_hat(s).3);
	let def = flag(def, "isJoypadLBPressed", |s| {
		s.buttons[pz_input::logic::joypad_values::BUTTON_LEFT_BUMPER]
	});
	let def = flag(def, "isJoypadRBPressed", |s| {
		s.buttons[pz_input::logic::joypad_values::BUTTON_RIGHT_BUMPER]
	});
	let def = flag(def, "isJoypadLeftStickButtonPressed", |s| s.buttons[BUTTON_LEFT_STICK]);
	let def = flag(def, "isJoypadRightStickButtonPressed", |s| s.buttons[BUTTON_RIGHT_STICK]);
	let def = flag(def, "isJoypadLTPressed", |s| {
		trigger(s, LEFT_TRIGGER_AXIS) > pz_input::logic::joypad_values::TRIGGER_PRESSED_ABOVE
	});
	let def = flag(def, "isJoypadRTPressed", |s| {
		trigger(s, RIGHT_TRIGGER_AXIS) > pz_input::logic::joypad_values::TRIGGER_PRESSED_ABOVE
	});
	let def = number(def, "getJoypadMovementAxisX", |s| stick_values(s, MOVEMENT_STICK).0);
	let def = number(def, "getJoypadMovementAxisY", |s| stick_values(s, MOVEMENT_STICK).1);
	let def = number(def, "getJoypadAimingAxisX", |s| stick_values(s, AIMING_STICK).0);
	let def = number(def, "getJoypadAimingAxisY", |s| stick_values(s, AIMING_STICK).1);
	def.build().statics
}

fn trigger(
	snapshot: &JoypadSnapshot,
	axis: usize,
) -> f32 {
	let bumper = if axis == LEFT_TRIGGER_AXIS {
		pz_input::logic::joypad_values::BUTTON_LEFT_BUMPER
	} else {
		pz_input::logic::joypad_values::BUTTON_RIGHT_BUMPER
	};
	trigger_value(snapshot, axis, false, bumper)
}

/// The GUID (`guid`) or the name of the controller in the slot, `???` for an empty slot (J1).
fn slot_text(
	c: &Cx<'_, '_, ClientState>,
	guid: bool,
) -> String {
	let slot = usize::try_from(c.int(0)).ok().filter(|&slot| slot < CONTROLLER_SLOTS);
	let joypads = c.state.input.joypads.borrow();
	match slot.map(|slot| &joypads[slot]).filter(|own| own.snapshot.connected) {
		Some(own) if guid => own.guid.clone(),
		Some(own) => own.name.clone(),
		None => EMPTY_SLOT_TEXT.to_owned(),
	}
}

/// `setControllerDeadZone(slot, axis, value)`: the host layer's dead zone of one axis; ignored for a slot or axis that is not there (J11).
fn set_dead_zone(c: &Cx<'_, '_, ClientState>) {
	let (Some(slot), Some(axis)) = (usize::try_from(c.int(0)).ok(), usize::try_from(c.int(1)).ok())
	else {
		return;
	};
	let mut joypads = c.state.input.joypads.borrow_mut();
	if let Some(zone) = joypads.get_mut(slot).and_then(|own| own.snapshot.dead_zones.get_mut(axis))
	{
		*zone = c.float32(2);
	}
}
