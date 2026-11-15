//! The Lua class `zombie.inventory.RecipeManager`: the lookups of the old recipe system. Only the evolved-recipe lookup the inventory's item menu makes is here.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.inventory.RecipeManager";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "RecipeManager", LONG_NAME)
		// pzr:dev D620 no recipe starts from any item: the evolved-recipe lookup answers an empty list, so the item menu offers no "add to" entry (the lookup rule K1 is specified, the recipe objects are not built)
		.static_fn(
			"getEvolvedRecipe",
			&[ParamType::Object, ParamType::Object, ParamType::Object, ParamType::Object],
			"ArrayList",
			|c| Ok(c.host.client().lists.make("ArrayList", Vec::new())),
		)
		.build()
}
