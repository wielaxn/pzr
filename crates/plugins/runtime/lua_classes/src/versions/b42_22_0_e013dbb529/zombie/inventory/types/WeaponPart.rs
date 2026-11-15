//! The Lua class `zombie.inventory.types.WeaponPart`: scopes, sights, pads and the other parts a weapon takes. A part counts uses like a drainable
//! that never loses one: `floor(1 / UseDelta)` of them (spec: sim/inventory-engine.md CR4, measured on the 11 parts of the build).

use std::rc::Rc;

use pz_items::drainable::max_uses_for;
use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::item_calls::read_item;

pub const LONG_NAME: &str = "zombie.inventory.types.WeaponPart";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "WeaponPart", LONG_NAME)
		.describe_as_item()
		.parent("InventoryItem")
		.method("getMaxUses", &[], "int", |c| uses_of(c, |uses, _| Return::Int(i64::from(uses))))
		.method("getCurrentUses", &[], "int", |c| {
			uses_of(c, |uses, _| Return::Int(i64::from(uses)))
		})
		.method("getCurrentUsesFloat", &[], "float", |c| {
			uses_of(c, |uses, delta| Return::Float(uses as f32 * delta))
		})
		.build()
}

/// What `answer` makes of the part's whole uses and its use delta.
fn uses_of(
	c: &crate::support::builder::Ctx<'_, '_>,
	answer: impl FnOnce(i32, f32) -> Return,
) -> Result<Return, pz_lua::Exception> {
	let delta = read_item(c, |item| item.fields().use_delta())?;
	Ok(answer(max_uses_for(delta), delta))
}
