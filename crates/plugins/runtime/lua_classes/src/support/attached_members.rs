//! The character's attached list: `initAttachedItems`, `setAttachedItem`, `getAttachedItem`, `removeAttachedItem`, `isAttachedItem` and
//! `getAttachedItems` (spec: sim/inventory-engine.md CE4). The items stay in the inventory; the list only says where they hang.

use pz_items::inventory::ContainerId;
use pz_lua::Return;

use crate::support::builder::ClassBuilder;
use crate::support::character_calls::{inventory, optional_item_arg, player};
use crate::support::item_lists::item_or_nil;
use crate::support::params::{TEXT, class, nothing};
use crate::support::target::Target;

const ITEM: &str = "InventoryItem";

/// Adds the attached-list members to `IsoGameCharacter`.
pub fn attached_members(b: ClassBuilder) -> ClassBuilder {
	b.method("initAttachedItems", &[TEXT], "void", |c| {
		let inventory = inventory(c, player(c)?)?;
		let group = c.text(0)?.to_owned();
		c.host.world_mut()?.items_mut().init_attached(inventory, &group);
		nothing()
	})
	.method("getAttachedItems", &[], "AttachedItems", |c| {
		let target = Target::AttachedList(player(c)?);
		let world = c.host.world()?;
		Ok(c.host.object(&world, target))
	})
	.method("getAttachedItem", &[TEXT], ITEM, |c| {
		let inventory = inventory(c, player(c)?)?;
		let item = c.host.world()?.items().attached_at(inventory, c.text(0)?);
		item_or_nil(c, item)
	})
	.method("setAttachedItem", &[TEXT, class(ITEM)], "void", |c| {
		let inventory = inventory(c, player(c)?)?;
		let location = c.text(0)?.to_owned();
		let item = optional_item_arg(c, 1)?;
		set_attached(c, inventory, &location, item)?;
		nothing()
	})
	.method("removeAttachedItem", &[class(ITEM)], "void", |c| {
		let inventory = inventory(c, player(c)?)?;
		let item = c.item_arg(0)?;
		c.host.world_mut()?.items_mut().remove_attached(inventory, item);
		nothing()
	})
	.method("isAttachedItem", &[class(ITEM)], "boolean", |c| {
		let inventory = inventory(c, player(c)?)?;
		let item = c.item_arg(0)?;
		let world = c.host.world()?;
		Ok(Return::Bool(world.items().attached_location_of(inventory, item).is_some()))
	})
}

/// CE4: the item hangs on the location when the character's group has it; an unknown location stores nothing. Nil takes off what hangs there.
fn set_attached(
	c: &crate::support::builder::Ctx<'_, '_>,
	inventory: ContainerId,
	location: &str,
	item: Option<pz_items::inventory::ItemId>,
) -> Result<(), pz_lua::Exception> {
	let mut world = c.host.world_mut()?;
	let mut items = world.items_mut();
	let Some(group) = items.attached_group(inventory).map(str::to_owned) else {
		return Ok(());
	};
	if !c.host.attached_book().borrow().has_location(&group, location) {
		return Ok(());
	}
	match item {
		Some(item) => items.set_attached(inventory, location, item),
		None => {
			if let Some(hanging) = items.attached_at(inventory, location) {
				items.remove_attached(inventory, hanging);
			}
		}
	}
	Ok(())
}
