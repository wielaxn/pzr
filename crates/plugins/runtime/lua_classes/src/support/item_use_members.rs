//! The members of an item that count uses, give its fluid container and its mod data. A plain item has one use; food, drainables and the other
//! kinds answer for themselves in their own class (spec: sim/inventory-engine.md CR4, CO5).

use pz_lua::Return;

use crate::support::builder::ClassBuilder;
use crate::support::item_calls::{read_item, this_item};
use crate::support::params::nothing;
use crate::support::target::Target;

/// The use count of an item that is not used up bit by bit, and its fraction.
const PLAIN_USES: i64 = 1;
const PLAIN_USE_FRACTION: f32 = 1.0;

/// Adds `getCurrentUses`, `getCurrentUsesFloat`, `getMaxUses`, `getUseDelta` and `getAge` as they read for a plain item.
pub fn use_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getCurrentUses", &[], "int", |_| Ok(Return::Int(PLAIN_USES)))
		.method("getCurrentUsesFloat", &[], "float", |_| Ok(Return::Float(PLAIN_USE_FRACTION)))
		.method("getMaxUses", &[], "int", |_| Ok(Return::Int(PLAIN_USES)))
		.method("getUseDelta", &[], "float", |c| {
			Ok(Return::Float(read_item(c, |item| item.fields().use_delta())?))
		})
		.method("getAge", &[], "float", |_| Ok(Return::Float(0.0)))
		// pzr:dev D426 an item with one use leaves its container when used and a food loses a hundredth of its hunger: no measurement of the use of such items exists, only of a drainable's
		.method("UseAndSync", &[], "void", |c| {
			let item = this_item(c)?;
			c.host.world_mut()?.items_mut().use_up_one(item);
			nothing()
		})
}

/// Adds `getFluidContainer` and `getModData`.
pub fn container_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getFluidContainer", &[], "FluidContainer", |c| {
		let has_fluids = read_item(c, |item| item.fluid_container().is_some())?;
		let item = this_item(c)?;
		let world = c.host.world()?;
		Ok(if has_fluids {
			c.host.object(&world, Target::ItemFluids(item))
		} else {
			Return::Null
		})
	})
	.method("getModData", &[], "KahluaTable", |c| {
		let table = c.host.item_mod_data(c.lua(), this_item(c)?)?;
		Ok(Return::Value(pz_lua::Value::Table(table)))
	})
}
