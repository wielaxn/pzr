//! The character's hands: the setters with their events, `removeFromHands`, the questions about what is held and worn, and the drops that
//! take a held item to the floor (spec: sim/inventory-engine.md CE1, CE5, EV1, EV2, EV4).

use pz_entities::hecs::Entity;
use pz_items::inventory::{Hand, ItemId};
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::{floor_square_of, inventory, optional_item_arg, player};
use crate::support::character_events::{fire_container_update, fire_hand_changes, fire_item_fall};
use crate::support::host::fail;
use crate::support::item_lists::item_or_nil;
use crate::support::params::{class, nothing};

const ITEM: &str = "InventoryItem";

/// Adds the hand members to `IsoGameCharacter`.
pub fn hand_members(b: ClassBuilder) -> ClassBuilder {
	let b = hand_getters(b);
	let b = hand_setters(b);
	let b = hand_questions(b);
	drop_members(b)
}

fn hand_getters(b: ClassBuilder) -> ClassBuilder {
	b.method("getPrimaryHandItem", &[], ITEM, |c| held(c, Hand::Primary)).method(
		"getSecondaryHandItem",
		&[],
		ITEM,
		|c| held(c, Hand::Secondary),
	)
}

fn held(
	c: &Ctx<'_, '_>,
	hand: Hand,
) -> Result<Return, Exception> {
	let inventory = inventory(c, player(c)?)?;
	let item = c.host.world()?.items().hand_item(inventory, hand);
	item_or_nil(c, item)
}

fn hand_setters(b: ClassBuilder) -> ClassBuilder {
	b.method("setPrimaryHandItem", &[class(ITEM)], "void", |c| set_hand(c, Hand::Primary))
		.method("setSecondaryHandItem", &[class(ITEM)], "void", |c| set_hand(c, Hand::Secondary))
		.method("removeFromHands", &[class(ITEM)], "boolean", |c| {
			let character = player(c)?;
			let inventory = inventory(c, character)?;
			let item = c.item_arg(0)?;
			let changes = c.host.world_mut()?.items_mut().remove_from_hands(inventory, item);
			fire_hand_changes(c, character, &changes)?;
			Ok(Return::Bool(true))
		})
}

/// CE1: the hand takes the item (or nothing) and its event fires once if the hand changed.
fn set_hand(
	c: &Ctx<'_, '_>,
	hand: Hand,
) -> Result<Return, Exception> {
	let character = player(c)?;
	let inventory = inventory(c, character)?;
	let item = optional_item_arg(c, 0)?;
	let change = c.host.world_mut()?.items_mut().set_hand(inventory, hand, item);
	fire_hand_changes(c, character, change.as_slice())?;
	nothing()
}

fn hand_questions(b: ClassBuilder) -> ClassBuilder {
	b.method("isPrimaryHandItem", &[class(ITEM)], "boolean", |c| in_hand(c, &[Hand::Primary]))
		.method("isSecondaryHandItem", &[class(ITEM)], "boolean", |c| {
			in_hand(c, &[Hand::Secondary])
		})
		.method("isHandItem", &[class(ITEM)], "boolean", |c| in_hand(c, &Hand::BOTH))
		.method("isItemInBothHands", &[class(ITEM)], "boolean", |c| {
			let (inventory, item) = (inventory(c, player(c)?)?, optional_item_arg(c, 0)?);
			let world = c.host.world()?;
			let held_in = |hand| item.is_some() && world.items().hand_item(inventory, hand) == item;
			Ok(Return::Bool(Hand::BOTH.into_iter().all(held_in)))
		})
		.method("isEquipped", &[class(ITEM)], "boolean", |c| {
			let (inventory, item) = (inventory(c, player(c)?)?, c.item_arg(0)?);
			let items = c.host.world()?;
			let items = items.items();
			Ok(Return::Bool(items.is_held_by(inventory, item) || items.is_worn_by(inventory, item)))
		})
		.method("isEquippedClothing", &[class(ITEM)], "boolean", |c| {
			let (inventory, item) = (inventory(c, player(c)?)?, c.item_arg(0)?);
			Ok(Return::Bool(c.host.world()?.items().is_worn_by(inventory, item)))
		})
}

/// Whether the item (nil is nothing) is in one of the given hands.
fn in_hand(
	c: &Ctx<'_, '_>,
	hands: &[Hand],
) -> Result<Return, Exception> {
	let (inventory, item) = (inventory(c, player(c)?)?, optional_item_arg(c, 0)?);
	let world = c.host.world()?;
	let held = hands
		.iter()
		.any(|&hand| item.is_some() && world.items().hand_item(inventory, hand) == item);
	Ok(Return::Bool(held))
}

/// CE5: the drops take the item out of the hand and the inventory onto the floor of the character's square; `dropHandItems` takes both hands, the heavy
/// items first and an item held in both hands once (player-death PE4, weapon-equip WE16).
fn drop_members(b: ClassBuilder) -> ClassBuilder {
	b.method("dropPrimaryHandItem", &[], "void", |c| drop_hand_items(c, &[Hand::Primary], false))
		.method("dropSecondaryHandItem", &[], "void", |c| {
			drop_hand_items(c, &[Hand::Secondary], false)
		})
		.method("dropHeavyItems", &[], "void", |c| drop_hand_items(c, &Hand::BOTH, true))
		.method("dropHandItems", &[], "void", |c| drop_hand_items(c, &Hand::BOTH, false))
}

fn drop_hand_items(
	c: &Ctx<'_, '_>,
	hands: &[Hand],
	only_heavy: bool,
) -> Result<Return, Exception> {
	let character = player(c)?;
	let inventory = inventory(c, character)?;
	let mut items: Vec<ItemId> = Vec::new();
	{
		let world = c.host.world()?;
		let store = world.items();
		for &hand in hands {
			let Some(item) = store.hand_item(inventory, hand) else {
				continue;
			};
			if (!only_heavy || store.is_heavy_item(item)) && !items.contains(&item) {
				items.push(item);
			}
		}
	}
	let world = c.host.world()?;
	items.sort_by_key(|&item| !world.items().is_heavy_item(item));
	drop(world);
	for item in items {
		drop_item(c, character, inventory, item)?;
	}
	nothing()
}

/// One item out of the hands onto the floor, with the events in their measured order: the hands, the container update, the fall.
fn drop_item(
	c: &Ctx<'_, '_>,
	character: Entity,
	inventory: pz_items::inventory::ContainerId,
	item: ItemId,
) -> Result<(), Exception> {
	// pzr:dev D286 the item lands on the square under the character whatever its floor; no solid-floor test, no sound
	let square = floor_square_of(c, character);
	let drop = {
		let mut world = c.host.world_mut()?;
		let drop_time = world.clock().age_hours();
		world.items_mut().drop_from_hands(inventory, item, square, drop_time)
	};
	fire_hand_changes(c, character, &drop.hand_changes)?;
	fire_container_update(c)?;
	fire_item_fall(c, item).map_err(|e| fail(e.0))
}
