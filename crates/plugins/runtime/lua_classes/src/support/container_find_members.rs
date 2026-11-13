//! Looking in a container: whether it holds an item, and the id lookups (spec: sim/inventory-engine.md CO3, CO9). The searches by type,
//! category, tag and function are the finder family (`container_finders`).

use pz_items::inventory::{ItemId, SearchScope};
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::container_args::this_container;
use crate::support::item_lists::item_or_nil;
use crate::support::params::{BOOLEAN, INT, LONG, class};

/// Adds `isEmpty`, `contains(item)`, `containsRecursive` and the id lookups.
pub fn find_members(b: ClassBuilder) -> ClassBuilder {
	id_members(holding_members(b))
}

fn holding_members(b: ClassBuilder) -> ClassBuilder {
	b.method("isEmpty", &[], "boolean", |c| {
		Ok(Return::Bool(c.host.world()?.items().container(this_container(c)?).items().is_empty()))
	})
	.method("contains", &[class("InventoryItem")], "boolean", |c| {
		let container = this_container(c)?;
		let item = c.item_arg(0)?;
		Ok(Return::Bool(c.host.world()?.items().container(container).lists(item)))
	})
	.method("contains", &[class("InventoryItem"), BOOLEAN], "boolean", |c| {
		let container = this_container(c)?;
		let item = c.item_arg(0)?;
		let world = c.host.world()?;
		let held = if c.bool(1) {
			world.items().contains_recursive(container, item)
		} else {
			world.items().container(container).lists(item)
		};
		Ok(Return::Bool(held))
	})
	.method("containsRecursive", &[class("InventoryItem")], "boolean", |c| {
		let container = this_container(c)?;
		let item = c.item_arg(0)?;
		Ok(Return::Bool(c.host.world()?.items().contains_recursive(container, item)))
	})
}

fn id_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getItemWithID", &[INT], "InventoryItem", |c| {
		item_with_id(c, SearchScope::ThisContainer)
	})
	.method("getItemWithIDRecursiv", &[INT], "InventoryItem", |c| {
		item_with_id(c, SearchScope::WithBags)
	})
	.method("getItemById", &[LONG], "InventoryItem", |c| {
		item_with_id(c, SearchScope::ThisContainer)
	})
	.method("containsID", &[INT], "boolean", |c| {
		let found = found_with_id(c, SearchScope::ThisContainer)?;
		Ok(Return::Bool(found.is_some()))
	})
}

fn found_with_id(
	c: &Ctx<'_, '_>,
	scope: SearchScope,
) -> Result<Option<ItemId>, Exception> {
	let container = this_container(c)?;
	Ok(c.host.world()?.items().item_with_id(container, c.int(0), scope))
}

fn item_with_id(
	c: &Ctx<'_, '_>,
	scope: SearchScope,
) -> Result<Return, Exception> {
	let found = found_with_id(c, scope)?;
	item_or_nil(c, found)
}
