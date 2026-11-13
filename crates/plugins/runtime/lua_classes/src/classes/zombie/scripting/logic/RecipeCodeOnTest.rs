//! The Lua class `zombie.scripting.logic.RecipeCodeOnTest`: the engine's own tests the recipes name. Written so far: the fish slicing test the
//! fishing hook calls (spec: sim/item-oncreate.md OC17).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;
use crate::support::params::class;

pub const LONG_NAME: &str = "zombie.scripting.logic.RecipeCodeOnTest";
const CLASS_NAME: &str = "RecipeCodeOnTest";
/// OC17: a fish is big enough to slice when its actual weight is more than this.
const SLICING_WEIGHT_ABOVE: f32 = 0.6;

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, CLASS_NAME, LONG_NAME)
		.static_fn(
			"cutFish",
			&[class("InventoryItem"), class("IsoGameCharacter")],
			"boolean",
			|c| {
				let item = c.item_arg(0)?;
				let world = c.host.world()?;
				Ok(Return::Bool(world.items().item(item).actual_weight() > SLICING_WEIGHT_ABOVE))
			},
		)
		.build()
}
