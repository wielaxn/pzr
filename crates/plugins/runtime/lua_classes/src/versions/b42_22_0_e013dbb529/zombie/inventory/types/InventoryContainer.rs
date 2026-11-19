//! The Lua class `zombie.inventory.types.InventoryContainer`.
//!
//! `InventoryItem` and its kinds: bags (`InventoryContainer`), food, drainables, weapons and clothing (spec
//! items-containers W, F, D, K; movement-combat C2, F1).
//!
//! An item of the world is one `Target::Item`; the class Lua sees depends on what the item is ([`item_class`]), and a
//! kind's class inherits the methods of `InventoryItem`.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::{Host, fail};
use crate::support::item_calls::{read_item, this_item};
use crate::support::params::{INT, class, nothing};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.inventory.types.InventoryContainer";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "InventoryContainer", LONG_NAME)
		.describe_as_item()
		.parent("InventoryItem")
		.method("getClothingItem", &[], "ClothingItem", |c| {
			let has_file = read_item(c, |item| item.facts().clothing_item().is_some())?;
			let item = this_item(c)?;
			let world = c.host.world()?;
			Ok(if has_file {
				c.host.object(&world, Target::ClothingFile(item))
			} else {
				Return::Null
			})
		})
		.method("getInventory", &[], "ItemContainer", |c| {
			let inner = inner_container(c)?;
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::Container(inner)))
		})
		.method("getItemContainer", &[], "ItemContainer", |c| {
			let inner = inner_container(c)?;
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::Container(inner)))
		})
		.method("setCapacity", &[INT], "void", |c| {
			let inner = inner_container(c)?;
			c.host.world_mut()?.items_mut().set_container_capacity(inner, c.int32(0));
			nothing()
		})
		.method("getCapacity", &[], "int", |c| {
			let item = this_item(c)?;
			let world = c.host.world()?;
			Ok(world
				.items()
				.item_capacity(item)
				.map_or(Return::Null, |capacity| Return::Int(i64::from(capacity))))
		})
		.method("getEffectiveCapacity", &[class("IsoGameCharacter")], "int", |c| {
			let item = this_item(c)?;
			let traits = match c.character_arg(0)? {
				Target::Player(handle) => c.host.world()?.capacity_traits(handle).map_err(fail)?,
				_ => Default::default(),
			};
			let world = c.host.world()?;
			Ok(world
				.items()
				.item_effective_capacity(item, &traits)
				.map_or(Return::Null, |capacity| Return::Int(i64::from(capacity))))
		})
		.method("setWeightReduction", &[INT], "void", |c| {
			let inner = inner_container(c)?;
			c.host.world_mut()?.items_mut().set_container_weight_reduction(inner, c.int32(0));
			nothing()
		})
		.method("getWeightReduction", &[], "int", |c| {
			let inner = inner_container(c)?;
			let world = c.host.world()?;
			let percent = world.items().container(inner).weight_reduction();
			Ok(Return::Int(i64::from(percent)))
		})
		.build()
}

fn inner_container(c: &Ctx<'_, '_>) -> Result<pz_items::inventory::ContainerId, Exception> {
	let item = this_item(c)?;
	c.host
		.world()?
		.items()
		.item(item)
		.inner_container()
		.ok_or_else(|| fail("the item holds nothing"))
}
