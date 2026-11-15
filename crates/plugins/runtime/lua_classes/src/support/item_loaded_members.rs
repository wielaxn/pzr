//! The members of an item that read and write the rounds a gun or magazine holds and the wetness of clothing: the state a loot item is made with
//! (spec: sim/loot-spawning.md LT13, LT18).

use pz_lua::Return;

use crate::support::builder::ClassBuilder;
use crate::support::item_calls::{read_item, this_item};
use crate::support::params::{BOOLEAN, FLOAT, INT, nothing};

// pzr:dev D523 the rounds of a gun and the wetness of clothing are stored values only: no rule fires, empties or dries them yet
/// Adds `getMaxAmmo`, `getCurrentAmmoCount`, `setCurrentAmmoCount`, `isContainsClip`, `setContainsClip`, `getWetness` and `setWetness`.
pub fn loaded_members(b: ClassBuilder) -> ClassBuilder {
	let b = round_members(b);
	wetness_members(b)
}

fn round_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getMaxAmmo", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_item(c, |item| item.fields().max_ammo())?)))
	})
	.method("getCurrentAmmoCount", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_item(c, |item| item.fields().current_ammo())?)))
	})
	.method("setCurrentAmmoCount", &[INT], "void", |c| {
		let item = this_item(c)?;
		let rounds = c.int32(0);
		c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_current_ammo(rounds);
		nothing()
	})
	.method("isContainsClip", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.fields().is_clip_inserted())?))
	})
	.method("setContainsClip", &[BOOLEAN], "void", |c| {
		let item = this_item(c)?;
		let inserted = c.bool(0);
		c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_clip_inserted(inserted);
		nothing()
	})
}

fn wetness_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getWetness", &[], "float", |c| {
		Ok(Return::Float(read_item(c, |item| item.fields().wetness())?))
	})
	.method("setWetness", &[FLOAT], "void", |c| {
		let item = this_item(c)?;
		let wetness = c.float32(0);
		c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_wetness(wetness);
		nothing()
	})
}
