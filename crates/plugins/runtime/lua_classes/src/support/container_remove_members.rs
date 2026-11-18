//! Taking items out of a container: `Remove`, `DoRemoveItem`, `RemoveAll`, `RemoveOneOf`, `clear` and the removals by id
//! (spec: sim/inventory-engine.md CO4, CO5, CO9).

use pz_items::inventory::{ContainerId, ItemId, SearchScope, TextRemoval};
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_events::fire_hand_changes;
use crate::support::container_args::{owner_of_inventory, this_container};
use crate::support::item_lists::{item_list, item_or_nil};
use crate::support::params::{BOOLEAN, INT, TEXT, class, nothing};

/// Adds the removing members.
pub fn remove_members(b: ClassBuilder) -> ClassBuilder {
	let b = remove_item_members(b);
	let b = remove_text_members(b);
	remove_id_members(b)
}

fn remove_item_members(b: ClassBuilder) -> ClassBuilder {
	b.method("Remove", &[class("InventoryItem")], "void", |c| {
		remove_item(c, this_container(c)?, c.item_arg(0)?)
	})
	.method("DoRemoveItem", &[class("InventoryItem")], "void", |c| {
		let container = this_container(c)?;
		let item = c.item_arg(0)?;
		c.host.world_mut()?.items_mut().remove_listed(container, item);
		nothing()
	})
	.method("clear", &[], "void", |c| {
		let container = this_container(c)?;
		c.host.world_mut()?.items_mut().remove_all_items(container);
		nothing()
	})
	.method("removeAllItems", &[], "void", |c| {
		let container = this_container(c)?;
		c.host.world_mut()?.items_mut().remove_all_items(container);
		nothing()
	})
}

/// `ItemContainer.Remove(item)` and `InventoryItem.Remove()`: the item leaves the container (aged first, CO12), and a hand of the container's owner that held
/// it lets go and fires its event (CO4).
pub fn remove_item(
	c: &Ctx<'_, '_>,
	container: ContainerId,
	item: ItemId,
) -> Result<Return, Exception> {
	let changes = {
		let mut world = c.host.world_mut()?;
		if world.items().container(container).lists(item) {
			// CO12: an item that leaves a container is aged first, in that container.
			world.update_food_age(item);
		}
		world.items_mut().remove_and_release_hands(container, item)
	};
	if !changes.is_empty()
		&& let Some(character) = owner_of_inventory(c, container)?
	{
		// CO4: a hand that let go of the item fires its event.
		fire_hand_changes(c, character, &changes)?;
	}
	nothing()
}

fn remove_text_members(b: ClassBuilder) -> ClassBuilder {
	b.method("Remove", &[TEXT], "void", |c| {
		let container = this_container(c)?;
		c.host.world_mut()?.items_mut().remove_first_of_short_type(container, c.text(0)?);
		nothing()
	})
	.method("RemoveOneOf", &[TEXT], "InventoryItem", |c| {
		remove_one_of(c, SearchScope::ThisContainer)
	})
	.method("RemoveOneOf", &[TEXT, BOOLEAN], "InventoryItem", |c| {
		remove_one_of(
			c,
			if c.bool(1) {
				SearchScope::WithBags
			} else {
				SearchScope::ThisContainer
			},
		)
	})
	.method("RemoveAll", &[TEXT], "ArrayList", |c| {
		let container = this_container(c)?;
		let removed =
			c.host.world_mut()?.items_mut().remove_all_of_type(container, c.text(0)?, None);
		item_list(c, &removed)
	})
	.method("RemoveAll", &[TEXT, INT], "ArrayList", |c| {
		let container = this_container(c)?;
		let limit = usize::try_from(c.int(1)).unwrap_or(0);
		let removed =
			c.host.world_mut()?.items_mut().remove_all_of_type(container, c.text(0)?, Some(limit));
		item_list(c, &removed)
	})
}

fn remove_one_of(
	c: &crate::support::builder::Ctx<'_, '_>,
	scope: SearchScope,
) -> Result<Return, pz_lua::Exception> {
	let container = this_container(c)?;
	let removal = c.host.world_mut()?.items_mut().remove_one_of(container, c.text(0)?, scope);
	match removal {
		TextRemoval::Nothing => item_or_nil(c, None),
		TextRemoval::Removed(item) | TextRemoval::UseTaken(item) => item_or_nil(c, Some(item)),
	}
}

fn remove_id_members(b: ClassBuilder) -> ClassBuilder {
	b.method("removeItemWithID", &[INT], "boolean", |c| {
		remove_with_id(c, SearchScope::ThisContainer)
	})
	.method("removeItemWithIDRecurse", &[INT], "boolean", |c| {
		remove_with_id(c, SearchScope::WithBags)
	})
}

/// `removeItemWithID`: removes the item with the id from the container that holds it (this one, or a bag inside it when asked).
fn remove_with_id(
	c: &crate::support::builder::Ctx<'_, '_>,
	scope: SearchScope,
) -> Result<Return, pz_lua::Exception> {
	let container = this_container(c)?;
	let mut world = c.host.world_mut()?;
	let found = world
		.items()
		.search_with_holders(container, scope)
		.into_iter()
		.find(|&(_, item)| i64::from(world.items().item(item).game_id()) == c.int(0));
	let Some((holder, item)) = found else {
		return Ok(Return::Bool(false));
	};
	Ok(Return::Bool(world.items_mut().remove_listed(holder, item)))
}
