//! The members of an item that keep or announce what an action does to it: the job text, the pages read, the switch of a light, and the
//! network notice of a changed item (spec: sim/timed-actions.md "Engine surface", TA40, TA41, TA53).

use pz_lua::{Exception, ParamType, Return, Value};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::floor_members::floor_square;
use crate::support::host::fail;
use crate::support::item_calls::{read_item, text_or_nil, this_item};
use crate::support::params::{BOOLEAN, INT, TEXT, class, nothing};
use crate::support::target::Target;

/// What `getWorldZRotation` reads before the item has a turn: not measured (QUESTIONS `sim.world.floor.rotation.001`).
const UNSET_ROTATION: i32 = -1;

/// Adds the state members to `InventoryItem`.
pub fn item_state_members(b: ClassBuilder) -> ClassBuilder {
	let b = job_members(b);
	switch_members(b)
}

fn job_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getJobType", &[], "String", |c| {
		read_item(c, |item| text_or_nil(item.fields().job_type()))
	})
	.method("setJobType", &[TEXT], "void", |c| {
		let (item, job) = (this_item(c)?, c.text(0)?.to_owned());
		c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_job_type(Some(job));
		nothing()
	})
}

/// Adds to `Literature` how far the reader got in it.
pub fn literature_state_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getAlreadyReadPages", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_item(c, |item| item.fields().already_read_pages())?)))
	})
	.method("setAlreadyReadPages", &[INT], "void", |c| {
		let (item, pages) = (this_item(c)?, c.int32(0));
		c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_already_read_pages(pages);
		nothing()
	})
}

/// A light or a device that is switched on and off; the sounds of the switch are the audio pass's.
fn switch_members(b: ClassBuilder) -> ClassBuilder {
	b.method("isActivated", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.fields().is_activated())?))
	})
	.method("setActivated", &[BOOLEAN], "void", |c| {
		let (item, on) = (this_item(c)?, c.bool(0));
		c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_activated(on);
		nothing()
	})
	// pzr:dev D401 the activate and deactivate calls of an item make no sound: sound is not wired into the actions (the audio pass)
	.method("playActivateSound", &[], "void", |_| nothing())
	.method("playDeactivateSound", &[], "void", |_| nothing())
	// pzr:dev D402 a changed item is not announced to a network (single player has no one to tell): the sync calls do nothing
	.method("syncItemFields", &[], "void", |_| nothing())
	.method("isOnGroundOrInsideBagOnSquare", &[class("IsoGridSquare")], "boolean", |c| {
		let item = this_item(c)?;
		let Some(Target::Square(square)) = c.target_arg(0)? else {
			return Ok(Return::Bool(false));
		};
		let world = c.host.world()?;
		let items = world.items();
		let here = floor_square(square);
		let on_square = items.floor_square_of(item) == Some(here);
		let in_bag_on_square = items
			.outermost_container_of_item(item)
			.and_then(|outer| items.containing_item(outer))
			.is_some_and(|bag| items.floor_square_of(bag) == Some(here));
		Ok(Return::Bool(on_square || in_bag_on_square))
	})
	.method("removeFromWorld", &[], "void", |c| {
		let item = this_item(c)?;
		c.host.world_mut()?.items_mut().remove_from_floor(item);
		nothing()
	})
	.method("getWorldZRotation", &[], "int", |c| {
		let turn = read_item(c, |item| item.fields().world_z_rotation())?;
		Ok(Return::Int(i64::from(turn.unwrap_or(UNSET_ROTATION))))
	})
	.method("setWorldZRotation", &[INT], "void", |c| {
		let (item, degrees) = (this_item(c)?, c.int32(0));
		c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_world_z_rotation(degrees);
		nothing()
	})
	.method("setWorldItem", &[ParamType::Object], "void", |_| nothing())
	.method("synchWithVisual", &[], "void", |_| nothing())
	// pzr:dev D413 an item holds no blood, no worker and no animal feed type: the blood level reads 0, the item is never bloody, the feed type as none, and who handled the item is not kept
	.method("getBloodLevel", &[], "float", |_| Ok(Return::Float(0.0)))
	.method("isBloody", &[], "boolean", |_| Ok(Return::Bool(false)))
	.method("getAnimalFeedType", &[], "String", |_| Ok(Return::Null))
	.method("setWorker", &[TEXT], "void", |_| nothing())
	.method("copyModData", &[ParamType::Object], "void", copy_mod_data)
	// pzr:dev D403 an item reads as not consumed by crafting: nothing marks items consumed while a crafting recipe runs yet
	.method("getIsCraftingConsumed", &[], "boolean", |_| Ok(Return::Bool(false)))
}

/// `copyModData(other)`: every key of the other item's mod data is set on this item's (a nil argument copies nothing).
fn copy_mod_data(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let Some(Target::Item(from)) = c.target_arg(0)? else {
		return nothing();
	};
	let to = this_item(c)?;
	let (source, target) =
		(c.host.item_mod_data(c.lua(), from)?, c.host.item_mod_data(c.lua(), to)?);
	let Ok(Value::Function(next)) = c.lua().globals().get_str("next") else {
		return Err(fail("no function next"));
	};
	let mut key = Value::Nil;
	loop {
		let pair =
			next.call(&[Value::Table(source.clone()), key]).map_err(|e| fail(e.message()))?;
		let Some(found) = pair.first().filter(|key| !matches!(key, Value::Nil)).cloned() else {
			return nothing();
		};
		let value = pair.get(1).cloned().unwrap_or(Value::Nil);
		target.set(&found, &value).map_err(|e| fail(e.to_string()))?;
		key = found;
	}
}
