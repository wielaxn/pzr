//! The Lua class `zombie.characters.AttachedItems.AttachedItems`.
//!
//! The list of what hangs on a character (`getAttachedItems()`): each entry a location of the character's group and the item attached there
//! (spec sim/inventory-engine.md CE4). The items stay in the inventory.

use std::rc::Rc;

use pz_entities::hecs::Entity;
use pz_items::inventory::ContainerId;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::inventory;
use crate::support::host::Host;
use crate::support::item_lists::item_or_nil;
use crate::support::params::{INT, TEXT, class, nothing};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.AttachedItems.AttachedItems";

const ITEM: &str = "InventoryItem";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "AttachedItems", LONG_NAME);
	let b = reads(b);
	changes(b).build()
}

fn this_list(c: &Ctx<'_, '_>) -> Result<(Entity, ContainerId), Exception> {
	let character = c.this_character()?;
	Ok((character, inventory(c, character)?))
}

fn reads(b: ClassBuilder) -> ClassBuilder {
	b.method("size", &[], "int", |c| {
		let (_, inventory) = this_list(c)?;
		Ok(Return::Int(c.host.world()?.items().attached_entries(inventory).len() as i64))
	})
	.method("isEmpty", &[], "boolean", |c| {
		let (_, inventory) = this_list(c)?;
		Ok(Return::Bool(c.host.world()?.items().attached_entries(inventory).is_empty()))
	})
	.method("get", &[INT], "AttachedItem", |c| {
		let (character, inventory) = this_list(c)?;
		let item = entry_item_at(c, inventory)?;
		let world = c.host.world()?;
		Ok(item.map_or(Return::Null, |item| {
			c.host.object(&world, Target::AttachedEntry(character, item))
		}))
	})
	.method("getItemByIndex", &[INT], ITEM, |c| {
		let (_, inventory) = this_list(c)?;
		item_or_nil(c, entry_item_at(c, inventory)?)
	})
	.method("getItem", &[TEXT], ITEM, |c| {
		let (_, inventory) = this_list(c)?;
		let item = c.host.world()?.items().attached_at(inventory, c.text(0)?);
		item_or_nil(c, item)
	})
	.method("getLocation", &[class(ITEM)], "String", |c| {
		let (_, inventory) = this_list(c)?;
		let item = c.item_arg(0)?;
		let world = c.host.world()?;
		let items = world.items();
		let location = items.attached_location_of(inventory, item);
		Ok(location.map_or(Return::Null, |location| Return::Text(location.to_owned())))
	})
	.method("contains", &[class(ITEM)], "boolean", |c| {
		let (_, inventory) = this_list(c)?;
		let item = c.item_arg(0)?;
		let world = c.host.world()?;
		Ok(Return::Bool(world.items().attached_location_of(inventory, item).is_some()))
	})
}

/// The item of the entry at the position given as argument 0, or none past the ends of the list.
fn entry_item_at(
	c: &Ctx<'_, '_>,
	inventory: ContainerId,
) -> Result<Option<pz_items::inventory::ItemId>, Exception> {
	let position = usize::try_from(c.int(0)).ok();
	let world = c.host.world()?;
	Ok(position
		.and_then(|at| world.items().attached_entries(inventory).get(at).map(|entry| entry.item)))
}

fn changes(b: ClassBuilder) -> ClassBuilder {
	b.method("remove", &[class(ITEM)], "void", |c| {
		let (_, inventory) = this_list(c)?;
		let item = c.item_arg(0)?;
		c.host.world_mut()?.items_mut().remove_attached(inventory, item);
		nothing()
	})
	.method("clear", &[], "void", |c| {
		let (_, inventory) = this_list(c)?;
		let mut world = c.host.world_mut()?;
		let mut items = world.items_mut();
		let hanging: Vec<_> =
			items.attached_entries(inventory).iter().map(|entry| entry.item).collect();
		for item in hanging {
			items.remove_attached(inventory, item);
		}
		nothing()
	})
}
