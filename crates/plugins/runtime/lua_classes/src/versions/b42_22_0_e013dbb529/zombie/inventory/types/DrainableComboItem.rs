//! The Lua class `zombie.inventory.types.DrainableComboItem`.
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
use crate::support::item_calls::this_item;
use crate::support::params::{FLOAT, INT, nothing};

pub const LONG_NAME: &str = "zombie.inventory.types.DrainableComboItem";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "DrainableComboItem", LONG_NAME)
		.describe_as_item()
		.parent("InventoryItem")
		.method("Use", &[], "void", |c| {
			let item = this_item(c)?;
			let mut world = c.host.world_mut()?;
			if world.items().item(item).drainable().is_none() {
				return Err(fail("the item is not drainable"));
			}
			world.items_mut().use_drainable(item);
			nothing()
		})
		.method("getCurrentUses", &[], "int", |c| {
			drain_value(c, |d| Return::Int(i64::from(d.current_uses())))
		})
		.method("getMaxUses", &[], "int", |c| {
			drain_value(c, |d| Return::Int(i64::from(d.max_uses())))
		})
		.method("getCurrentUsesFloat", &[], "float", |c| {
			drain_value(c, |d| Return::Float(d.current_uses_float()))
		})
		.method("getUseDelta", &[], "float", |c| drain_value(c, |d| Return::Float(d.use_delta())))
		.method("getHeat", &[], "float", |c| drain_value(c, |d| Return::Float(d.heat())))
		.method("setCurrentUses", &[INT], "void", |c| {
			change_drainable(c, |d| d.set_current_uses(c.int32(0)))
		})
		.method("setCurrentUsesFloat", &[FLOAT], "void", |c| {
			change_drainable(c, |d| d.set_current_uses_float(c.float(0)))
		})
		.build()
}

fn drain_value(
	c: &Ctx<'_, '_>,
	read: impl Fn(&pz_items::drainable::Drainable) -> Return,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let items = world.items();
	let drainable =
		items.item(item).drainable().ok_or_else(|| fail("the item is not drainable"))?;
	Ok(read(drainable))
}

fn change_drainable(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut pz_items::drainable::Drainable),
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let mut world = c.host.world_mut()?;
	let mut items = world.items_mut();
	let drainable =
		items.item_mut(item).drainable_mut().ok_or_else(|| fail("the item is not drainable"))?;
	change(drainable);
	nothing()
}
