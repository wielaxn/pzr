//! The events a character's slots fire (spec: sim/inventory-engine.md EV1, EV2, EV4): the hand events, the container update and the fall of a
//! dropped item. They run the Lua listeners, which call back into the world, so a caller fires them with the world not borrowed.

use pz_entities::hecs::Entity;
use pz_items::inventory::{Hand, HandChange, ItemId};
use pz_lua::{Exception, Return, Value};

use crate::support::builder::Ctx;
use crate::support::character_variables::restore_weapon_type;
use crate::support::host::fail;
use crate::support::target::Target;

/// The global function that runs the listeners of an event.
const TRIGGER: &str = "triggerEvent";
/// EV1: fired when the primary hand changes.
const EQUIP_PRIMARY: &str = "OnEquipPrimary";
/// EV1: fired when the secondary hand changes.
const EQUIP_SECONDARY: &str = "OnEquipSecondary";
/// EV2: something around the character changed (fired without an argument by the drop calls).
const CONTAINER_UPDATE: &str = "OnContainerUpdate";
/// EV4: an item fell to the floor.
const ITEM_FALL: &str = "onItemFall";

/// EV1: the `Weapon` variable follows the hands (PN2), then the event of each hand that changed fires, with the character and the item now in the hand
/// (nothing for an emptied hand).
pub fn fire_hand_changes(
	c: &Ctx<'_, '_>,
	character: Entity,
	changes: &[HandChange],
) -> Result<(), Exception> {
	if !changes.is_empty() {
		restore_weapon_type(c.host, character)?;
	}
	for change in changes {
		let event = match change.hand {
			Hand::Primary => EQUIP_PRIMARY,
			Hand::Secondary => EQUIP_SECONDARY,
		};
		let mut arguments = vec![object_value(c, Target::Player(character))?];
		if let Some(item) = change.now {
			arguments.push(object_value(c, Target::Item(item))?);
		}
		fire_event(c, event, arguments)?;
	}
	Ok(())
}

/// EV2: fires the container update with no argument.
pub fn fire_container_update(c: &Ctx<'_, '_>) -> Result<(), Exception> {
	fire_event(c, CONTAINER_UPDATE, Vec::new())
}

/// EV4: fires the fall of an item.
pub fn fire_item_fall(
	c: &Ctx<'_, '_>,
	item: ItemId,
) -> Result<(), Exception> {
	fire_event(c, ITEM_FALL, vec![object_value(c, Target::Item(item))?])
}

/// Runs the listeners of the event. A host with no event machinery has no listeners; one that fails in a listener is logged by the machinery.
pub fn fire_event(
	c: &Ctx<'_, '_>,
	event: &str,
	arguments: Vec<Value>,
) -> Result<(), Exception> {
	let Ok(Value::Function(trigger)) = c.lua().globals().get_str(TRIGGER) else {
		return Ok(());
	};
	let mut all = vec![Value::text(event)];
	all.extend(arguments);
	trigger.call(&all).map_err(|error| fail(error.message()))?;
	Ok(())
}

/// The Lua object that stands for a target.
pub fn object_value(
	c: &Ctx<'_, '_>,
	target: Target,
) -> Result<Value, Exception> {
	let object = {
		let world = c.host.world()?;
		c.host.object(&world, target)
	};
	let Return::Object {
		bits,
		class,
	} = object
	else {
		return Err(fail("a target is not an object"));
	};
	c.lua().make_object(bits, &class).map_err(|e| fail(e.to_string()))
}
