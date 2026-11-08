//! The fields of a saved object that hold what the world keeps as an object's state: a door or window open or locked, a curtain drawn, a
//! light switch on.

use pz_save::object::{Door, ObjectKind, Window};
use pz_world::object_state::{DoorLock, DoorState, ObjectState, WindowState};

/// Writes the state the world keeps into the saved object of the same class. A class the world keeps no state for, or a state of
/// another class than the saved object's, changes nothing.
pub fn put_state(
	saved: &mut ObjectKind,
	state: ObjectState,
) {
	match (saved, state) {
		(ObjectKind::Door(door), ObjectState::Door(state)) => put_door(door, state),
		(ObjectKind::Window(window), ObjectState::Window(state)) => put_window(window, state),
		(
			ObjectKind::Curtain(curtain),
			ObjectState::Curtain {
				open,
			},
		) => curtain.open = open,
		(
			ObjectKind::LightSwitch(switch),
			ObjectState::LightSwitch {
				on,
			},
		) => switch.on = on,
		_ => {}
	}
}

fn put_door(
	door: &mut Door,
	state: DoorState,
) {
	door.open = state.open;
	door.locked = state.lock != DoorLock::Unlocked;
	door.locked_by_key = state.lock == DoorLock::LockedByKey;
	door.key_id = state.key_number;
}

fn put_window(
	window: &mut Window,
	state: WindowState,
) {
	window.open = state.open;
	window.destroyed = state.smashed;
	window.glass_removed = state.glass_removed;
	window.locked = state.locked;
	window.permanently_locked = state.permanently_locked;
}
