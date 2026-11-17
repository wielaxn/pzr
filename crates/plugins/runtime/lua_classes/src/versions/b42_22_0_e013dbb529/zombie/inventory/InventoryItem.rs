//! The Lua class `zombie.inventory.InventoryItem`.
//!
//! `InventoryItem` and its kinds: bags (`InventoryContainer`), food, drainables, weapons and clothing (spec
//! items-containers W, F, D, K; movement-combat C2, F1).
//!
//! An item of the world is one `Target::Item`; the class Lua sees depends on what the item is ([`item_class`]), and a
//! kind's class inherits the methods of `InventoryItem`.

use std::rc::Rc;

use pz_items::inventory::{Item, ItemId};
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::Host;
use crate::support::item_calls::this_item;
use crate::support::item_creation_members::look_members;
use crate::support::item_field_members::field_members;
use crate::support::item_identity_members::identity_members;
use crate::support::item_loaded_members::loaded_members;
use crate::support::item_menu_members::item_menu_members;
use crate::support::item_pane_members::{item_neutral_members, item_pane_members};
use crate::support::item_script_value_members::item_script_value_members;
use crate::support::item_script_members::item_script_members;
use crate::support::item_start_members::item_start_members;
use crate::support::item_state_members::item_state_members;
use crate::support::item_tooltip_members::item_tooltip_members;
use crate::support::item_use_members::{container_members, use_members};
use crate::support::location_constants::location_object;
use crate::support::params::{FLOAT, INT, nothing};

pub const LONG_NAME: &str = "zombie.inventory.InventoryItem";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "InventoryItem", LONG_NAME).describe_as_item();
	let b = identity_members(b);
	let b = item_start_members(b);
	let b = item_script_members(b);
	let b = item_script_value_members(b);
	let b = item_pane_members(b);
	let b = item_neutral_members(b);
	let b = item_menu_members(b);
	let b = item_tooltip_members(b);
	let b = item_state_members(b);
	let b = field_members(b);
	let b = loaded_members(b);
	let b = look_members(b);
	let b = use_members(b);
	let b = container_members(b);
	let b = weights(b);
	let b = condition(b);
	places(b).build()
}

/// Weight when loose, held, worn and with contents (spec W).
fn weights(b: ClassBuilder) -> ClassBuilder {
	b.method("setActualWeight", &[FLOAT], "void", |c| {
		let item = this_item(c)?;
		c.host.world_mut()?.items_mut().item_mut(item).set_actual_weight(c.float32(0));
		nothing()
	})
	.method("getActualWeight", &[], "float", |c| {
		float_of(c, |store, item| store.item(item).actual_weight())
	})
	.method("getWeight", &[], "float", |c| float_of(c, |store, item| store.item(item).weight()))
	.method("getContentsWeight", &[], "float", |c| {
		float_of(c, |store, item| store.contents_weight(item))
	})
	.method("getUnequippedWeight", &[], "float", |c| {
		float_of(c, |store, item| store.unequipped_weight(item))
	})
	.method("getEquippedWeight", &[], "float", |c| {
		float_of(c, |store, item| store.equipped_weight(item))
	})
	.method("getHotbarEquippedWeight", &[], "float", |c| {
		float_of(c, |store, item| store.hotbar_equipped_weight(item))
	})
	.method("getInventoryWeight", &[], "float", |c| {
		float_of(c, |store, item| store.bag_inventory_weight(item))
	})
	.method("getMaxItemSize", &[], "float", |c| {
		float_of(c, |store, item| store.item(item).max_item_size())
	})
}

fn float_of(
	c: &Ctx<'_, '_>,
	read: impl Fn(&pz_items::inventory::ItemStore, ItemId) -> f32,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	Ok(Return::Float(read(&world.items(), item)))
}

/// Condition and its limits (spec K).
fn condition(b: ClassBuilder) -> ClassBuilder {
	b.method("getCondition", &[], "int", |c| int_of(c, |item| item.condition().current()))
		.method("getConditionMax", &[], "int", |c| int_of(c, |item| item.condition().max()))
		.method("getConditionLowerChance", &[], "int", |c| {
			int_of(c, |item| item.condition().lower_chance_one_in())
		})
		.method("isBroken", &[], "boolean", |c| {
			let item = this_item(c)?;
			let world = c.host.world()?;
			Ok(Return::Bool(world.items().item(item).condition().is_broken()))
		})
		.method("setCondition", &[INT], "void", |c| {
			let item = this_item(c)?;
			let mut world = c.host.world_mut()?;
			world.items_mut().item_mut(item).condition_mut().set_current(c.int32(0));
			nothing()
		})
		.method("setConditionMax", &[INT], "void", |c| {
			let item = this_item(c)?;
			let mut world = c.host.world_mut()?;
			world.items_mut().item_mut(item).condition_mut().set_max(c.int32(0));
			nothing()
		})
}

fn int_of(
	c: &Ctx<'_, '_>,
	read: impl Fn(&Item) -> i32,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	Ok(Return::Int(i64::from(read(world.items().item(item)))))
}

/// The category and where the item is worn or equipped.
fn places(b: ClassBuilder) -> ClassBuilder {
	b.method("getCategory", &[], "String", |c| {
		let item = this_item(c)?;
		let world = c.host.world()?;
		Ok(Return::Text(world.items().item(item).category_name().to_owned()))
	})
	.method("getBodyLocation", &[], "ItemBodyLocation", |c| location_of(c, Item::body_location))
	.method("canBeEquipped", &[], "ItemBodyLocation", |c| location_of(c, Item::equip_location))
}

fn location_of(
	c: &Ctx<'_, '_>,
	read: impl for<'a> Fn(&'a Item) -> Option<&'a str>,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let items = world.items();
	let Some(name) = read(items.item(item)) else {
		return Ok(Return::Null);
	};
	let name = name.to_owned();
	drop(items);
	drop(world);
	location_object(c, &name)
}
