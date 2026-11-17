//! Putting items into a container: `AddItem` of an item or a type text, `AddItems`, and the calls that are `AddItem` under other names
//! (spec: sim/inventory-engine.md CO1, CO2, CO12, CR1).

use pz_items::environment::EmptySuffix;
use pz_items::inventory::{AddCheck, ContainerId, ItemId};
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::container_args::this_container;
use crate::support::item_creation::make_item_from_text;
use crate::support::item_lists::{item_list, item_or_nil};
use crate::support::params::{INT, TEXT, class};

/// Adds the `AddItem` family and `AddItems`.
pub fn add_members(b: ClassBuilder) -> ClassBuilder {
	let b = add_one_members(b);
	add_many_members(b)
}

fn add_one_members(b: ClassBuilder) -> ClassBuilder {
	let item = class("InventoryItem");
	b.method("AddItem", &[TEXT], "InventoryItem", |c| {
		let container = this_container(c)?;
		let made = make_item_from_text(c, c.text(0)?, EmptySuffix::NotAllowed)?;
		if let Some(item) = made {
			c.host.world_mut()?.items_mut().add_item(container, item);
		}
		item_or_nil(c, made)
	})
	.method("AddItem", std::slice::from_ref(&item), "InventoryItem", add_item_call)
	.method("addItem", std::slice::from_ref(&item), "InventoryItem", add_item_call)
	.method("DoAddItem", std::slice::from_ref(&item), "InventoryItem", add_item_call)
	.method("DoAddItemBlind", &[item], "InventoryItem", add_item_call)
}

/// `AddItem(item)` and the two names that are the same call.
fn add_item_call(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let container = this_container(c)?;
	let item = c.item_arg(0)?;
	let added = add_item_object(c, container, item)?;
	item_or_nil(c, added)
}

/// CO1 and CO12: the refusals, then the item is aged in the container it leaves and moved. Gives the item the container now holds under
/// that id, or none when the call is refused.
fn add_item_object(
	c: &Ctx<'_, '_>,
	container: ContainerId,
	item: ItemId,
) -> Result<Option<ItemId>, Exception> {
	let check = c.host.world()?.items().check_add(container, item);
	match check {
		AddCheck::HoldsTheContainer => Ok(None),
		AddCheck::AlreadyHeld(held) => Ok(Some(held)),
		AddCheck::Allowed => {
			let mut world = c.host.world_mut()?;
			world.update_food_age(item);
			world.items_mut().add_item(container, item);
			Ok(Some(item))
		}
	}
}

fn add_many_members(b: ClassBuilder) -> ClassBuilder {
	b.method("AddItems", &[TEXT, INT], "ArrayList", |c| {
		let added = add_copies(c, c.text(0)?, c.int(1))?;
		item_list(c, &added)
	})
	// pzr:dev D267 the given item is not added: `count` new items of its type are; the original's choice is not measured
	.method("AddItems", &[class("InventoryItem"), INT], "ArrayList", |c| {
		let full_type = c.host.world()?.items().item(c.item_arg(0)?).full_type().to_owned();
		let added = add_copies(c, &full_type, c.int(1))?;
		item_list(c, &added)
	})
}

/// `AddItems`: makes `count` items of the type text and adds each; an unknown text makes none.
fn add_copies(
	c: &Ctx<'_, '_>,
	text: &str,
	count: i64,
) -> Result<Vec<ItemId>, Exception> {
	let container = this_container(c)?;
	let mut added = Vec::new();
	for _ in 0..count {
		let Some(item) = make_item_from_text(c, text, EmptySuffix::NotAllowed)? else {
			break;
		};
		c.host.world_mut()?.items_mut().add_item(container, item);
		added.push(item);
	}
	Ok(added)
}
