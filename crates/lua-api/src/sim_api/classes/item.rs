//! `InventoryItem` and its kinds: bags (`InventoryContainer`), food, drainables, weapons and clothing (spec
//! items-containers W, F, D, K; movement-combat C2, F1).
//!
//! An item of the world is one `Target::Item`; the class Lua sees depends on what the item is ([`item_class`]), and a
//! kind's class inherits the methods of `InventoryItem`.

use std::rc::Rc;

use pz_items::inventory::{Item, ItemId};
use pz_lua::{ClassDef, Exception, ParamType, Return};

use super::super::builder::{ClassBuilder, Ctx};
use super::super::host::{Host, fail};
use super::super::target::Target;

const FLOAT: ParamType = ParamType::Float;
const INT: ParamType = ParamType::Int;
const BOOLEAN: ParamType = ParamType::Boolean;

fn class(name: &str) -> ParamType {
	ParamType::Class(name.to_owned())
}

fn nothing() -> Result<Return, Exception> {
	Ok(Return::Void)
}

/// The class Lua sees for an item.
pub fn item_class(item: &Item) -> &'static str {
	if item.inner_container().is_some() {
		"InventoryContainer"
	} else if item.food().is_some() {
		"Food"
	} else if item.drainable().is_some() {
		"DrainableComboItem"
	} else if item.weapon().is_some() {
		"HandWeapon"
	} else if item.body_location().is_some() {
		"Clothing"
	} else {
		"InventoryItem"
	}
}

pub fn classes(host: &Rc<Host>) -> Vec<ClassDef> {
	vec![
		item_base(host),
		bag(host),
		food(host),
		drainable(host),
		weapon(host),
		ClassBuilder::new(host, "Clothing", "zombie.inventory.types.Clothing")
			.parent("InventoryItem")
			.build(),
	]
}

fn this_item(c: &Ctx<'_, '_>) -> Result<ItemId, Exception> {
	match c.this()? {
		Target::Item(item) => Ok(item),
		_ => Err(fail("not an item")),
	}
}

fn item_base(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "InventoryItem", "zombie.inventory.InventoryItem");
	let b = weights(b);
	let b = condition(b);
	places(b).build()
}

/// Weight when loose, held, worn and with contents (spec W).
fn weights(b: ClassBuilder) -> ClassBuilder {
	b.method("setActualWeight", &[FLOAT], "void", |c| {
		let item = this_item(c)?;
		c.host
			.world_mut()?
			.items_mut()
			.item_mut(item)
			.set_actual_weight(c.float32(0));
		nothing()
	})
	.method("getActualWeight", &[], "float", |c| {
		float_of(c, |store, item| store.item(item).actual_weight())
	})
	.method("getWeight", &[], "float", |c| {
		float_of(c, |store, item| store.item(item).weight())
	})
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
	Ok(Return::Float(read(world.items(), item)))
}

/// Condition and its limits (spec K).
fn condition(b: ClassBuilder) -> ClassBuilder {
	b.method("getCondition", &[], "int", |c| {
		int_of(c, |item| item.condition().current())
	})
	.method("getConditionMax", &[], "int", |c| {
		int_of(c, |item| item.condition().max())
	})
	.method("getConditionLowerChance", &[], "int", |c| {
		int_of(c, |item| item.condition().lower_chance_one_in())
	})
	.method("isBroken", &[], "boolean", |c| {
		let item = this_item(c)?;
		let world = c.host.world()?;
		Ok(Return::Bool(
			world.items().item(item).condition().is_broken(),
		))
	})
	.method("setCondition", &[INT], "void", |c| {
		let item = this_item(c)?;
		let mut world = c.host.world_mut()?;
		world
			.items_mut()
			.item_mut(item)
			.condition_mut()
			.set_current(c.int32(0));
		nothing()
	})
	.method("setConditionMax", &[INT], "void", |c| {
		let item = this_item(c)?;
		let mut world = c.host.world_mut()?;
		world
			.items_mut()
			.item_mut(item)
			.condition_mut()
			.set_max(c.int32(0));
		nothing()
	})
}

fn int_of(c: &Ctx<'_, '_>, read: impl Fn(&Item) -> i32) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	Ok(Return::Int(i64::from(read(world.items().item(item)))))
}

/// The category and where the item is worn or equipped.
fn places(b: ClassBuilder) -> ClassBuilder {
	b.method("getCategory", &[], "String", |c| {
		let item = this_item(c)?;
		let world = c.host.world()?;
		Ok(world
			.items()
			.item(item)
			.category()
			.name()
			.map_or(Return::Null, |name| Return::Text(name.to_owned())))
	})
	.method("getBodyLocation", &[], "ItemBodyLocation", |c| {
		location_of(c, Item::body_location)
	})
	.method("canBeEquipped", &[], "ItemBodyLocation", |c| {
		location_of(c, Item::equip_location)
	})
}

fn location_of(
	c: &Ctx<'_, '_>,
	read: impl for<'a> Fn(&'a Item) -> Option<&'a str>,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let Some(name) = read(world.items().item(item)) else {
		return Ok(Return::Null);
	};
	let target = c.host.location(name);
	Ok(c.host.object(&world, target))
}

fn bag(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(
		host,
		"InventoryContainer",
		"zombie.inventory.types.InventoryContainer",
	)
	.parent("InventoryItem")
	.method("getInventory", &[], "ItemContainer", |c| {
		let inner = inner_container(c)?;
		let world = c.host.world()?;
		Ok(c.host.object(&world, Target::Container(inner)))
	})
	.method("setCapacity", &[INT], "void", |c| {
		let inner = inner_container(c)?;
		c.host
			.world_mut()?
			.items_mut()
			.set_container_capacity(inner, c.int32(0));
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
	.method(
		"getEffectiveCapacity",
		&[class("IsoGameCharacter")],
		"int",
		|c| {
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
		},
	)
	.method("setWeightReduction", &[INT], "void", |c| {
		let inner = inner_container(c)?;
		c.host
			.world_mut()?
			.items_mut()
			.set_container_weight_reduction(inner, c.int32(0));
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

fn food(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "Food", "zombie.inventory.types.Food").parent("InventoryItem");
	let b = food_reads(b);
	food_changes(b).build()
}

fn food_value(
	c: &Ctx<'_, '_>,
	read: impl Fn(&pz_items::food::Food, &pz_items::quirks::Quirks) -> f32,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let quirks = *world.items().quirks();
	let food = world
		.items()
		.item(item)
		.food()
		.ok_or_else(|| fail("the item is not food"))?;
	Ok(Return::Float(read(food, &quirks)))
}

fn food_flag(
	c: &Ctx<'_, '_>,
	read: impl Fn(&pz_items::food::Food) -> bool,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let food = world
		.items()
		.item(item)
		.food()
		.ok_or_else(|| fail("the item is not food"))?;
	Ok(Return::Bool(read(food)))
}

/// What the state and values of a food read (spec F1 to F5).
fn food_reads(b: ClassBuilder) -> ClassBuilder {
	b.method("getAge", &[], "float", |c| food_value(c, |f, _| f.age()))
		.method("isFresh", &[], "boolean", |c| {
			food_flag(c, |f| f.is_fresh())
		})
		.method("isRotten", &[], "boolean", |c| {
			food_flag(c, |f| f.is_rotten())
		})
		.method("isCooked", &[], "boolean", |c| {
			food_flag(c, |f| f.is_cooked())
		})
		.method("isBurnt", &[], "boolean", |c| {
			food_flag(c, |f| f.is_burnt())
		})
		.method("getHungChange", &[], "float", |c| {
			food_value(c, |f, _| f.stored_hunger())
		})
		.method("getHungerChange", &[], "float", |c| {
			food_value(c, |f, quirks| f.hunger_change(quirks))
		})
		.method("getThirstChange", &[], "float", |c| {
			food_value(c, |f, _| f.thirst_change())
		})
		.method("getStressChange", &[], "float", |c| {
			food_value(c, |f, _| f.stress_change())
		})
		.method("getEnduranceChange", &[], "float", |c| {
			food_value(c, |f, _| f.endurance_change())
		})
		.method("getBoredomChange", &[], "float", |c| {
			food_value(c, |f, _| f.boredom_change())
		})
		.method("getUnhappyChange", &[], "float", |c| {
			food_value(c, |f, _| f.unhappy_change())
		})
}

fn food_changes(b: ClassBuilder) -> ClassBuilder {
	b.method("updateAge", &[], "void", |c| {
		let item = this_item(c)?;
		let mut world = c.host.world_mut()?;
		world.update_food_age(item);
		nothing()
	})
	.method("setAge", &[FLOAT], "void", |c| {
		change_food(c, |f| f.set_age(c.float32(0)))
	})
	.method("setHungChange", &[FLOAT], "void", |c| {
		change_food(c, |f| f.set_stored_hunger(c.float32(0)))
	})
	.method("setCooked", &[BOOLEAN], "void", |c| {
		change_food(c, |f| f.set_cooked(c.bool(0)))
	})
	.method("setBurnt", &[BOOLEAN], "void", |c| {
		change_food(c, |f| f.set_burnt(c.bool(0)))
	})
}

fn change_food(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut pz_items::food::Food),
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let mut world = c.host.world_mut()?;
	let food = world
		.items_mut()
		.item_mut(item)
		.food_mut()
		.ok_or_else(|| fail("the item is not food"))?;
	change(food);
	nothing()
}

fn drainable(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(
		host,
		"DrainableComboItem",
		"zombie.inventory.types.DrainableComboItem",
	)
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
	.method("getUseDelta", &[], "float", |c| {
		drain_value(c, |d| Return::Float(d.use_delta()))
	})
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
	let drainable = world
		.items()
		.item(item)
		.drainable()
		.ok_or_else(|| fail("the item is not drainable"))?;
	Ok(read(drainable))
}

fn change_drainable(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut pz_items::drainable::Drainable),
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let mut world = c.host.world_mut()?;
	let drainable = world
		.items_mut()
		.item_mut(item)
		.drainable_mut()
		.ok_or_else(|| fail("the item is not drainable"))?;
	change(drainable);
	nothing()
}

fn weapon(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "HandWeapon", "zombie.inventory.types.HandWeapon")
		.parent("InventoryItem")
		.method("getCriticalChance", &[], "float", |c| {
			weapon_value(c, |w| Return::Float(w.script.critical_chance))
		})
		.method("getJamGunChance", &[], "float", |c| {
			weapon_value(c, |w| Return::Float(w.script.jam_chance))
		})
		.method("isTwoHandWeapon", &[], "boolean", |c| {
			weapon_value(c, |w| Return::Bool(w.script.two_handed))
		})
		.method("isAlwaysKnockdown", &[], "boolean", |c| {
			weapon_value(c, |w| Return::Bool(w.script.always_knockdown))
		})
		.method("isJammed", &[], "boolean", |c| {
			weapon_value(c, |w| Return::Bool(w.jammed))
		})
		.method("setJammed", &[BOOLEAN], "void", |c| {
			let item = this_item(c)?;
			let mut world = c.host.world_mut()?;
			let weapon = world
				.items_mut()
				.item_mut(item)
				.weapon_mut()
				.ok_or_else(|| fail("the item is not a weapon"))?;
			weapon.jammed = c.bool(0);
			nothing()
		})
		.method("checkJam", &[class("IsoPlayer"), BOOLEAN], "boolean", |c| {
			let item = this_item(c)?;
			let Some(Target::Player(handle)) = c.target_arg(0)? else {
				return Err(fail("the first argument is not a player"));
			};
			let jammed = c
				.host
				.world_mut()?
				.check_jam(handle, item, c.bool(1))
				.map_err(fail)?;
			Ok(Return::Bool(jammed))
		})
		.build()
}

fn weapon_value(
	c: &Ctx<'_, '_>,
	read: impl Fn(&pz_items::weapon::Weapon) -> Return,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let weapon = world
		.items()
		.item(item)
		.weapon()
		.ok_or_else(|| fail("the item is not a weapon"))?;
	Ok(read(weapon))
}
