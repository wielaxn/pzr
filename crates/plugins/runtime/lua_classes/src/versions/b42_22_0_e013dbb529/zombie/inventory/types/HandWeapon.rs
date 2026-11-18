//! The Lua class `zombie.inventory.types.HandWeapon`.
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
use crate::support::params::{BOOLEAN, class, nothing};
use crate::support::target::Target;
use crate::support::weapon_script_members::weapon_script_members;
use crate::support::weapon_state_members::weapon_state_members;
use crate::support::weapon_wear_members::weapon_wear_members;

pub const LONG_NAME: &str = "zombie.inventory.types.HandWeapon";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "HandWeapon", LONG_NAME)
		.describe_as_item()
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
		.method("isJammed", &[], "boolean", |c| weapon_value(c, |w| Return::Bool(w.jammed)))
		.method("setJammed", &[BOOLEAN], "void", |c| {
			let item = this_item(c)?;
			let mut world = c.host.world_mut()?;
			let mut items = world.items_mut();
			let weapon = items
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
			let jammed = c.host.world_mut()?.check_jam(handle, item, c.bool(1)).map_err(fail)?;
			Ok(Return::Bool(jammed))
		});
	weapon_wear_members(weapon_state_members(weapon_script_members(b))).build()
}

fn weapon_value(
	c: &Ctx<'_, '_>,
	read: impl Fn(&pz_items::weapon::Weapon) -> Return,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let items = world.items();
	let weapon = items.item(item).weapon().ok_or_else(|| fail("the item is not a weapon"))?;
	Ok(read(weapon))
}
