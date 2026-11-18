//! The members of a hand weapon that read and set its wear: sharpness, head condition, the repair count and the parts mounted on it (spec:
//! sim/weapon-items.md WI9; sim/weapon-wear.md WW1, WW10, "Lua-visible API"). The condition itself is the item's (`getCondition`, `setCondition`).
//! Fitting and removing parts, the wear checks and the repairs are other tasks.

use pz_data_items::items::KeyValue;
use pz_items::inventory::ItemId;
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::item_calls::{read_item, this_item};
use crate::support::item_lists::{item_list, item_or_nil};
use crate::support::params::{FLOAT, INT, TEXT, nothing};

/// The tag of a weapon an edge tool can sharpen (spec weapon-wear WW11).
const SHARPENABLE_TAG: &str = "base:sharpenable";

/// Adds the sharpness, head condition, repair count and part members to `HandWeapon`.
pub fn weapon_wear_members(b: ClassBuilder) -> ClassBuilder {
	let b = sharpness_members(b);
	let b = head_members(b);
	let b = repair_members(b);
	part_members(b)
}

fn sharpness_members(b: ClassBuilder) -> ClassBuilder {
	b.method("hasSharpness", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.has_sharpness())?))
	})
	.method("getSharpness", &[], "float", |c| {
		Ok(Return::Float(read_item(c, |item| item.sharpness())?))
	})
	.method("getMaxSharpness", &[], "float", |c| {
		Ok(Return::Float(read_item(c, |item| item.max_sharpness())?))
	})
	.method("setSharpness", &[FLOAT], "void", |c| {
		let (item, sharpness) = (this_item(c)?, c.float32(0));
		c.host.world_mut()?.items_mut().item_mut(item).set_sharpness(sharpness);
		nothing()
	})
	.method("isDull", &[], "boolean", |c| Ok(Return::Bool(read_item(c, |item| item.is_dull())?)))
	.method("isSharpenable", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.facts().has_tag(SHARPENABLE_TAG))?))
	})
}

fn head_members(b: ClassBuilder) -> ClassBuilder {
	b.method("hasHeadCondition", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.has_head_condition())?))
	})
	.method("getHeadCondition", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_item(c, |item| item.head_condition())?)))
	})
	.method("getHeadConditionMax", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_item(c, |item| item.head_condition_max())?)))
	})
	.method("setHeadCondition", &[INT], "void", |c| {
		let (item, condition) = (this_item(c)?, c.int32(0));
		c.host.world_mut()?.items_mut().item_mut(item).set_head_condition(condition);
		nothing()
	})
}

fn repair_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getHaveBeenRepaired", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_item(c, |item| item.times_repaired())?)))
	})
	.method("setHaveBeenRepaired", &[INT], "void", |c| {
		let (item, times) = (this_item(c)?, c.int32(0));
		c.host.world_mut()?.items_mut().item_mut(item).set_times_repaired(times);
		nothing()
	})
}

fn part_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getAllWeaponParts", &[], "ArrayList", |c| {
		let parts = mounted_parts(c)?;
		item_list(c, &parts)
	})
	.method("getWeaponPart", &[TEXT], "WeaponPart", |c| {
		let wanted = c.text(0)?.to_owned();
		let found = mounted_parts(c)?
			.into_iter()
			.find(|&part| part_type_of(c, part).as_deref() == Some(wanted.as_str()));
		item_or_nil(c, found)
	})
}

fn mounted_parts(c: &Ctx<'_, '_>) -> Result<Vec<ItemId>, Exception> {
	read_item(c, |item| item.weapon().map(|weapon| weapon.parts().to_vec()).unwrap_or_default())
}

/// The `PartType` the script of a part gives.
fn part_type_of(
	c: &Ctx<'_, '_>,
	part: ItemId,
) -> Option<String> {
	let world = c.host.world().ok()?;
	let full_type = world.items().item(part).full_type().to_owned();
	let data = world.item_data().ok()?;
	match data.catalog.get(&full_type)?.key_value("parttype")? {
		KeyValue::Text(text) | KeyValue::Identifier(text) => Some(text.clone()),
		_ => None,
	}
}
