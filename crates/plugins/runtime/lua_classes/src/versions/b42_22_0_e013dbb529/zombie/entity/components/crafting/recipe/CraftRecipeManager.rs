//! The Lua class `zombie.entity.components.crafting.recipe.CraftRecipeManager`: the lookups of the craft recipe system. Only the lookup the inventory's item
//! menu makes is here.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.entity.components.crafting.recipe.CraftRecipeManager";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "CraftRecipeManager", LONG_NAME)
		// pzr:dev D742 the other items a recipe of an item takes are not looked up: the answer is an empty list (the stock's lists for a food, a tool and a bag were empty)
		.static_fn(
			"getUniqueRecipeItems",
			&[ParamType::Object, ParamType::Object, ParamType::Object],
			"ArrayList",
			|c| Ok(c.host.client().lists.make("ArrayList", Vec::new())),
		)
		.build()
}
