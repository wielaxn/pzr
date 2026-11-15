//! The Lua class `zombie.characters.IsoSurvivor`: a survivor character made from a description. The main menu makes one for the character
//! preview. Making one fires `OnCreateSurvivor(survivor)` and then `OnCreateLivingCharacter(survivor, description)` (spec/ui/boot-and-flow.md
//! B6, spec/ui/events.md). So far its description and its (empty) inventory can be read back.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return, Value};

use crate::support::client::ClientState;
use crate::support::client::state_class::{Cx, StateClass};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, INT};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.IsoSurvivor";
const CLASS_NAME: &str = "IsoSurvivor";
const EVENT_CREATE_SURVIVOR: &str = "OnCreateSurvivor";
const EVENT_CREATE_LIVING_CHARACTER: &str = "OnCreateLivingCharacter";
/// The Lua global that fires an event by name.
const TRIGGER_EVENT: &str = "triggerEvent";

/// The class over the host's world, which holds the survivor's inventory, and the host's client state.
pub fn build(host: &Rc<Host>) -> ClassDef {
	let host = host.clone();
	let description = ParamType::Class("SurvivorDesc".to_string());
	StateClass::<ClientState>::new(host.client(), CLASS_NAME, LONG_NAME)
		.constructor(&[description, ParamType::Object, INT, INT, INT], move |c| {
			let described = c.value(0).unwrap_or(Value::Nil);
			let inventory = new_inventory(c, &host)?;
			let made = c.state.survivors.make(CLASS_NAME, vec![described.clone(), inventory]);
			let Return::Object {
				bits,
				..
			} = &made
			else {
				return Ok(made);
			};
			let survivor =
				c.lua().make_object(*bits, CLASS_NAME).map_err(|e| Exception(e.to_string()))?;
			fire(c, EVENT_CREATE_SURVIVOR, std::slice::from_ref(&survivor))?;
			fire(c, EVENT_CREATE_LIVING_CHARACTER, &[survivor, described])?;
			Ok(made)
		})
		.method("getDescriptor", &[], "SurvivorDesc", |c| Ok(Return::Value(part(c, 0)?)))
		.method("getInventory", &[], "ItemContainer", |c| Ok(Return::Value(part(c, 1)?)))
		// the survivor's sex is its description's (one shared description for now, registry D123)
		.method("setFemale", &[BOOLEAN], "void", |c| {
			c.state.survivor.borrow_mut().female = c.bool(0);
			Ok(Return::Void)
		})
		.method("isFemale", &[], "boolean", |c| Ok(Return::Bool(c.state.survivor.borrow().female)))
		.build()
}

/// An empty container for the survivor's belongings, as a Lua value.
fn new_inventory(
	c: &Cx<'_, '_, ClientState>,
	host: &Rc<Host>,
) -> Result<Value, Exception> {
	let mut world = host.world_mut()?;
	let container = world.items_mut().add_free_container();
	let Return::Object {
		bits,
		class,
	} = host.object(&world, Target::Container(container))
	else {
		return Ok(Value::Nil);
	};
	c.lua().make_object(bits, &class).map_err(|e| Exception(e.to_string()))
}

/// One of the values a survivor holds: 0 the description it was made from, 1 its inventory.
fn part(
	c: &Cx<'_, '_, ClientState>,
	at: usize,
) -> Result<Value, Exception> {
	let held = c.state.survivors.with(c.call(), |slot| slot.get(at).cloned())?;
	Ok(held.unwrap_or(Value::Nil))
}

/// Fires an event from the engine side of a call.
fn fire(
	c: &Cx<'_, '_, ClientState>,
	event: &str,
	arguments: &[Value],
) -> Result<(), Exception> {
	let Ok(Value::Function(trigger)) = c.lua().globals().get_str(TRIGGER_EVENT) else {
		return Ok(());
	};
	let mut all = vec![Value::text(event)];
	all.extend_from_slice(arguments);
	trigger.call(&all).map(|_| ()).map_err(|error| Exception(error.to_string()))
}
