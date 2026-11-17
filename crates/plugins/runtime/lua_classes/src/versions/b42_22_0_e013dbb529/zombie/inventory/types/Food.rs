//! The Lua class `zombie.inventory.types.Food`.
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
use crate::support::item_calls::{read_item, text_or_nil, this_item};
use crate::support::item_creation_members::nutrition_members;
use crate::support::params::{BOOLEAN, FLOAT, INT, TEXT, nothing};

pub const LONG_NAME: &str = "zombie.inventory.types.Food";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "Food", LONG_NAME).describe_as_item().parent("InventoryItem");
	let b = food_reads(b);
	let b = food_states(b);
	let b = nutrition_members(b);
	food_changes(b).build()
}

fn food_value(
	c: &Ctx<'_, '_>,
	read: impl Fn(&pz_items::food::Food, &pz_items::quirks::Quirks) -> f32,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let quirks = *world.items().quirks();
	let items = world.items();
	let food = items.item(item).food().ok_or_else(|| fail("the item is not food"))?;
	Ok(Return::Float(read(food, &quirks)))
}

fn food_use_count(
	c: &Ctx<'_, '_>,
	read: impl Fn(&pz_items::food::Food) -> i32,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let items = world.items();
	let food = items.item(item).food().ok_or_else(|| fail("the item is not food"))?;
	Ok(Return::Int(i64::from(read(food))))
}

fn food_flag(
	c: &Ctx<'_, '_>,
	read: impl Fn(&pz_items::food::Food) -> bool,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let items = world.items();
	let food = items.item(item).food().ok_or_else(|| fail("the item is not food"))?;
	Ok(Return::Bool(read(food)))
}

/// What the state and values of a food read (spec F1 to F5).
fn food_reads(b: ClassBuilder) -> ClassBuilder {
	b.method("getAge", &[], "float", |c| food_value(c, |f, _| f.age()))
		.method("isFresh", &[], "boolean", |c| food_flag(c, |f| f.is_fresh()))
		.method("isRotten", &[], "boolean", |c| food_flag(c, |f| f.is_rotten()))
		.method("isCooked", &[], "boolean", |c| food_flag(c, |f| f.is_cooked()))
		.method("isBurnt", &[], "boolean", |c| food_flag(c, |f| f.is_burnt()))
		.method("getHeat", &[], "float", |c| food_value(c, |f, _| f.heat()))
		.method("getCurrentUses", &[], "int", |c| food_use_count(c, |f| f.current_uses()))
		.method("getMaxUses", &[], "int", |c| food_use_count(c, |f| f.max_uses()))
		.method("getCurrentUsesFloat", &[], "float", |c| {
			food_value(c, |f, _| f.current_uses_float())
		})
		.method("getHungChange", &[], "float", |c| food_value(c, |f, _| f.stored_hunger()))
		.method("getHungerChange", &[], "float", |c| {
			food_value(c, |f, quirks| f.hunger_change(quirks))
		})
		.method("getThirstChange", &[], "float", |c| food_value(c, |f, _| f.thirst_change()))
		.method("getStressChange", &[], "float", |c| food_value(c, |f, _| f.stress_change()))
		.method("getEnduranceChange", &[], "float", |c| food_value(c, |f, _| f.endurance_change()))
		.method("getBoredomChange", &[], "float", |c| food_value(c, |f, _| f.boredom_change()))
		.method("getUnhappyChange", &[], "float", |c| food_value(c, |f, _| f.unhappy_change()))
		.method("getFoodSicknessChange", &[], "float", |c| {
			food_value(c, |f, _| f.food_sickness_change())
		})
		.method("getPoisonPower", &[], "int", |c| food_use_count(c, |f| f.poison_power() as i32))
		.method("getFluReduction", &[], "int", |c| food_use_count(c, |f| f.flu_reduction()))
		.method("getPainReduction", &[], "int", |c| food_use_count(c, |f| f.pain_reduction()))
}

// pzr:dev D543 a food is never frozen and never tainted, and its freezing time stays 0: no rule freezes a food or taints one yet
fn food_states(b: ClassBuilder) -> ClassBuilder {
	b.method("isFrozen", &[], "boolean", |_| Ok(Return::Bool(false)))
		.method("getFreezingTime", &[], "float", |_| Ok(Return::Float(0.0)))
		.method("isTainted", &[], "boolean", |_| Ok(Return::Bool(false)))
}

fn food_changes(b: ClassBuilder) -> ClassBuilder {
	b.method("getChef", &[], "String", |c| read_item(c, |item| text_or_nil(item.fields().chef())))
		.method("setChef", &[TEXT], "void", |c| {
			let (item, chef) = (this_item(c)?, c.text(0)?.to_owned());
			c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_chef(Some(chef));
			nothing()
		})
		.method("updateAge", &[], "void", |c| {
			let item = this_item(c)?;
			let mut world = c.host.world_mut()?;
			world.update_food_age(item);
			nothing()
		})
		.method("setAge", &[FLOAT], "void", |c| change_food(c, |f| f.set_age(c.float32(0))))
		.method("setHungChange", &[FLOAT], "void", |c| {
			change_food(c, |f| f.set_stored_hunger(c.float32(0)))
		})
		.method("setPoisonPower", &[INT], "void", |c| {
			change_food(c, |f| f.set_poison_power(c.int32(0) as f32))
		})
		.method("setCooked", &[BOOLEAN], "void", |c| change_food(c, |f| f.set_cooked(c.bool(0))))
		.method("setBurnt", &[BOOLEAN], "void", |c| change_food(c, |f| f.set_burnt(c.bool(0))))
}

fn change_food(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut pz_items::food::Food),
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let mut world = c.host.world_mut()?;
	let mut items = world.items_mut();
	let food = items.item_mut(item).food_mut().ok_or_else(|| fail("the item is not food"))?;
	change(food);
	nothing()
}
