//! The members of a character's own worn list (`getWornItems()`) and of its entries: the world's half of the classes `WornItems` and `WornItem`
//! (spec: sim/inventory-engine.md CE2). The survivor description's list is the worn list of the character that holds its clothes.

use std::rc::Rc;

use pz_entities::hecs::Entity;
use pz_items::inventory::{ContainerId, ItemId};
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::{inventory, optional_item_arg};
use crate::support::host::{Host, fail};
use crate::support::item_lists::{item_list, item_or_nil};
use crate::support::location_constants::location_object;
use crate::support::params::{INT, class, nothing};
use crate::support::target::Target;
use crate::support::worn_members::{human_group, location_arg, wear};

const ITEM: &str = "InventoryItem";
const LOCATION: &str = "ItemBodyLocation";

/// The world's `WornItems` members: the list of the worn items of one character.
pub fn worn_list_class(
	host: &Rc<Host>,
	name: &str,
	long_name: &str,
) -> ClassDef {
	let b = ClassBuilder::new(host, name, long_name);
	let b = size_and_entries(b);
	let b = lookups(b);
	changes(b).build()
}

/// The world's `WornItem` members: one entry, a location and the item worn there.
pub fn worn_entry_class(
	host: &Rc<Host>,
	name: &str,
	long_name: &str,
) -> ClassDef {
	ClassBuilder::new(host, name, long_name)
		.method("getLocation", &[], LOCATION, |c| {
			let (character, item) = this_entry(c)?;
			let inventory = inventory(c, character)?;
			let location =
				c.host.world()?.items().worn_location_of(inventory, item).map(str::to_owned);
			let Some(location) = location else {
				return Err(fail("the worn item is not on the list"));
			};
			location_object(c, &location)
		})
		.method("getItem", &[], ITEM, |c| item_or_nil(c, Some(this_entry(c)?.1)))
		.build()
}

fn this_entry(c: &Ctx<'_, '_>) -> Result<(Entity, ItemId), Exception> {
	match c.this()? {
		Target::WornEntry(character, item) => Ok((character, item)),
		_ => Err(fail("not a worn item")),
	}
}

fn this_list(c: &Ctx<'_, '_>) -> Result<(Entity, ContainerId), Exception> {
	let character = c.this_character()?;
	Ok((character, inventory(c, character)?))
}

fn size_and_entries(b: ClassBuilder) -> ClassBuilder {
	b.method("size", &[], "int", |c| {
		let (_, inventory) = this_list(c)?;
		Ok(Return::Int(c.host.world()?.items().worn_entries(inventory).len() as i64))
	})
	.method("isEmpty", &[], "boolean", |c| {
		let (_, inventory) = this_list(c)?;
		Ok(Return::Bool(c.host.world()?.items().worn_entries(inventory).is_empty()))
	})
	.method("get", &[INT], "WornItem", |c| {
		let (character, inventory) = this_list(c)?;
		let item = worn_item_at(c, inventory)?;
		let world = c.host.world()?;
		Ok(item
			.map_or(Return::Null, |item| c.host.object(&world, Target::WornEntry(character, item))))
	})
	.method("getItemByIndex", &[INT], ITEM, |c| {
		let (_, inventory) = this_list(c)?;
		item_or_nil(c, worn_item_at(c, inventory)?)
	})
	.method("getItems", &[], "List", |c| {
		let (_, inventory) = this_list(c)?;
		let items = c.host.world()?.items().worn_items(inventory);
		item_list(c, &items)
	})
}

/// The worn item at the position given as argument 0, or none past the ends of the list.
fn worn_item_at(
	c: &Ctx<'_, '_>,
	inventory: ContainerId,
) -> Result<Option<ItemId>, Exception> {
	let position = usize::try_from(c.int(0)).ok();
	let world = c.host.world()?;
	Ok(position.and_then(|at| world.items().worn_entries(inventory).get(at).map(|worn| worn.item)))
}

fn lookups(b: ClassBuilder) -> ClassBuilder {
	b.method("getBodyLocationGroup", &[], "BodyLocationGroup", |c| Ok(human_group(c)))
		.method("getItem", &[class(LOCATION)], ITEM, |c| {
			let (_, inventory) = this_list(c)?;
			let location = location_arg(c, 0)?;
			let item = c.host.world()?.items().worn_at(inventory, &location);
			item_or_nil(c, item)
		})
		.method("getLocation", &[class(ITEM)], LOCATION, |c| {
			let (_, inventory) = this_list(c)?;
			let item = c.item_arg(0)?;
			let location =
				c.host.world()?.items().worn_location_of(inventory, item).map(str::to_owned);
			location.map_or(Ok(Return::Null), |name| location_object(c, &name))
		})
		.method("contains", &[class(ITEM)], "boolean", |c| {
			let (_, inventory) = this_list(c)?;
			let item = c.item_arg(0)?;
			Ok(Return::Bool(c.host.world()?.items().is_worn_by(inventory, item)))
		})
		.method("getItemById", &[INT], ITEM, |c| {
			let (_, inventory) = this_list(c)?;
			let world = c.host.world()?;
			let items = world.items();
			let found = items
				.worn_items(inventory)
				.into_iter()
				.find(|&item| i64::from(items.item(item).game_id()) == c.int(0));
			item_or_nil(c, found)
		})
}

fn changes(b: ClassBuilder) -> ClassBuilder {
	b.method("clear", &[], "void", |c| {
		let (_, inventory) = this_list(c)?;
		c.host.world_mut()?.items_mut().clear_worn(inventory);
		nothing()
	})
	.method("remove", &[class(ITEM)], "void", |c| {
		let (_, inventory) = this_list(c)?;
		let item = c.item_arg(0)?;
		c.host.world_mut()?.items_mut().remove_worn(inventory, item);
		nothing()
	})
	.method("setItem", &[class(LOCATION), class(ITEM)], "void", |c| {
		let (character, inventory) = this_list(c)?;
		let location = location_arg(c, 0)?;
		match optional_item_arg(c, 1)? {
			Some(item) => wear(c, character, &location, item)?,
			None => remove_at(c, inventory, &location)?,
		}
		nothing()
	})
}

fn remove_at(
	c: &Ctx<'_, '_>,
	inventory: ContainerId,
	location: &str,
) -> Result<(), Exception> {
	let mut world = c.host.world_mut()?;
	let mut items = world.items_mut();
	if let Some(item) = items.worn_at(inventory, location) {
		items.remove_worn(inventory, item);
	}
	Ok(())
}
