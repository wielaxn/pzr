//! The members of the Lua class `IsoDoor`: the toggle a character makes, the silent flip, and what a script reads and sets of a door's locks and key
//! (spec: sim/world-interaction.md WI5 to WI8; sim/doors-windows.md D1 to D4).

use pz_lua::{Exception, Return};
use pz_world::{DoorLock, is_obstructed};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_events::fire_container_update;
use crate::support::door_calls::{
	DoorPlace, change_state, could_be_open, is_animating, read_door, set_locked, set_locked_by_key,
	toggle, toggle_silently, with_view,
};
use crate::support::params::{BOOLEAN, INT, class, nothing};
use crate::support::target::Target;

/// Adds the door members to the class builder.
pub fn door_members(b: ClassBuilder) -> ClassBuilder {
	let b = acting(b);
	let b = locks(b);
	reads(b)
}

fn this_place(c: &Ctx<'_, '_>) -> Result<DoorPlace, Exception> {
	match c.this()? {
		Target::Object(object) => DoorPlace::of_object(c.host, object),
		_ => Err(crate::support::host::fail("not a door")),
	}
}

/// `ToggleDoor(character)` and its relatives.
fn acting(b: ClassBuilder) -> ClassBuilder {
	let character = class("IsoGameCharacter");
	b.method("ToggleDoor", std::slice::from_ref(&character), "void", |c| {
		let result = toggle(c.host, this_place(c)?, c.character_arg(0)?)?;
		if result.0.flipped {
			fire_container_update(c)?;
		}
		nothing()
	})
	.method("ToggleDoorSilent", &[], "void", |c| {
		toggle_silently(c.host, this_place(c)?)?;
		nothing()
	})
	.method("couldBeOpen", &[character], "boolean", |c| {
		Ok(Return::Bool(could_be_open(c.host, this_place(c)?, c.character_arg(0)?)?))
	})
}

/// The lock flags and the key number.
fn locks(b: ClassBuilder) -> ClassBuilder {
	b.method("isLocked", &[], "boolean", |c| {
		Ok(Return::Bool(read_door(c.host, this_place(c)?)?.state.lock != DoorLock::Unlocked))
	})
	.method("isLockedByKey", &[], "boolean", |c| {
		Ok(Return::Bool(read_door(c.host, this_place(c)?)?.state.lock == DoorLock::LockedByKey))
	})
	.method("setLocked", &[BOOLEAN], "void", set_plain_lock)
	.method("setIsLocked", &[BOOLEAN], "void", set_plain_lock)
	.method("setLockedByKey", &[BOOLEAN], "void", |c| {
		let locked = c.bool(0);
		change_state(c.host, this_place(c)?, |state| set_locked_by_key(state, locked))?;
		nothing()
	})
	.method("getKeyId", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_door(c.host, this_place(c)?)?.state.key_number)))
	})
	.method("setKeyId", &[INT], "void", |c| {
		let number = c.int32(0);
		change_state(c.host, this_place(c)?, |state| pz_world::DoorState {
			key_number: number,
			..state
		})?;
		nothing()
	})
	.method("checkKeyId", &[], "void", |_| nothing())
}

fn set_plain_lock(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let locked = c.bool(0);
	change_state(c.host, this_place(c)?, |state| set_locked(state, locked))?;
	nothing()
}

/// What a door is.
fn reads(b: ClassBuilder) -> ClassBuilder {
	b.method("IsOpen", &[], "boolean", |c| {
		Ok(Return::Bool(read_door(c.host, this_place(c)?)?.state.open))
	})
	.method("isAnimating", &[], "boolean", |c| {
		Ok(Return::Bool(is_animating(c.host, this_place(c)?)?))
	})
	.method("getNorth", &[], "boolean", |c| {
		Ok(Return::Bool(read_door(c.host, this_place(c)?)?.site.north))
	})
	.method("isBarricaded", &[], "boolean", |c| {
		Ok(Return::Bool(read_door(c.host, this_place(c)?)?.state.barricade.is_some()))
	})
	.method("isHoppable", &[], "boolean", |c| {
		Ok(Return::Bool(read_door(c.host, this_place(c)?)?.sprite.hoppable))
	})
	.method("isObstructed", &[], "boolean", |c| {
		let door = read_door(c.host, this_place(c)?)?;
		Ok(Return::Bool(with_view(c.host, |world| is_obstructed(world, &door.site))?))
	})
}
