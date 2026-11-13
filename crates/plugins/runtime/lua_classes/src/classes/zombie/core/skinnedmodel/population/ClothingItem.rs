//! The Lua class `zombie.core.skinnedmodel.population.ClothingItem`: the clothing file a piece of clothing is made from, as far as an item shows it
//! (spec: data/clothing-outfits.md; sim/inventory-engine.md CR7).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.core.skinnedmodel.population.ClothingItem";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ClothingItem", LONG_NAME)
		.method("getAllowRandomTint", &[], "boolean", |c| {
			let Target::ClothingFile(item) = c.this()? else {
				return Err(fail("not a clothing file"));
			};
			let world = c.host.world()?;
			let data = world.item_data().map_err(fail)?;
			let items = world.items();
			let name = items.item(item).facts().clothing_item();
			let allows = name
				.and_then(|name| data.clothing.get(name))
				.is_some_and(|look| look.allow_random_tint);
			Ok(Return::Bool(allows))
		})
		.build()
}
