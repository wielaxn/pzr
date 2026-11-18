//! The members of a hand weapon that read and set what a gun holds besides its rounds: the chambered round, the spent cases, the magazine flag and the
//! fire mode (spec: sim/weapon-items.md WI9; sim/weapon-firearms.md WF6, WF20, WF21). The limits are the item's: a chamber only on a gun with one, spent
//! cases from 0 to the drum's capacity, a magazine only in a gun that takes one.

use pz_items::weapon::Weapon;
use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::fail;
use crate::support::item_calls::{read_item, text_or_nil, this_item};
use crate::support::params::{BOOLEAN, INT, nothing};

/// Adds the chamber, spent case, magazine and fire mode members to `HandWeapon`.
pub fn weapon_state_members(b: ClassBuilder) -> ClassBuilder {
	let b = chamber_members(b);
	let b = spent_case_members(b);
	let b = magazine_members(b);
	fire_mode_members(b)
}

fn chamber_members(b: ClassBuilder) -> ClassBuilder {
	b.method("isRoundChambered", &[], "boolean", |c| {
		weapon_value(c, |weapon| Return::Bool(weapon.is_round_chambered()))
	})
	.method("setRoundChambered", &[BOOLEAN], "void", |c| {
		let chambered = c.bool(0);
		change_weapon(c, |weapon| weapon.set_round_chambered(chambered))
	})
}

fn spent_case_members(b: ClassBuilder) -> ClassBuilder {
	b.method("isSpentRoundChambered", &[], "boolean", |c| {
		weapon_value(c, |weapon| Return::Bool(weapon.is_spent_round_chambered()))
	})
	.method("setSpentRoundChambered", &[BOOLEAN], "void", |c| {
		let spent = c.bool(0);
		change_weapon(c, |weapon| weapon.set_spent_round_chambered(spent))
	})
	.method("getSpentRoundCount", &[], "int", |c| {
		weapon_value(c, |weapon| Return::Int(i64::from(weapon.spent_round_count())))
	})
	.method("setSpentRoundCount", &[INT], "void", |c| {
		let (item, count) = (this_item(c)?, c.int32(0));
		c.host.world_mut()?.items_mut().item_mut(item).set_spent_round_count(count);
		nothing()
	})
}

fn magazine_members(b: ClassBuilder) -> ClassBuilder {
	b.method("setContainsClip", &[BOOLEAN], "void", |c| {
		let (item, inserted) = (this_item(c)?, c.bool(0));
		c.host.world_mut()?.items_mut().item_mut(item).set_magazine_inserted(inserted);
		nothing()
	})
}

fn fire_mode_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getFireMode", &[], "String", |c| {
		read_item(c, |item| text_or_nil(item.weapon().and_then(Weapon::fire_mode)))
	})
	.method("isSelectFire", &[], "boolean", |c| {
		weapon_value(c, |weapon| Return::Bool(weapon.is_select_fire()))
	})
	.method("cycleFireMode", &[], "void", |c| change_weapon(c, Weapon::cycle_fire_mode))
}

/// What `read` makes of the weapon the call was made on.
fn weapon_value(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&Weapon) -> Return,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let items = world.items();
	let weapon = items.item(item).weapon().ok_or_else(|| fail("the item is not a weapon"))?;
	Ok(read(weapon))
}

/// Runs `change` on the weapon the call was made on.
fn change_weapon(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut Weapon),
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let mut world = c.host.world_mut()?;
	let mut items = world.items_mut();
	let weapon =
		items.item_mut(item).weapon_mut().ok_or_else(|| fail("the item is not a weapon"))?;
	change(weapon);
	nothing()
}
