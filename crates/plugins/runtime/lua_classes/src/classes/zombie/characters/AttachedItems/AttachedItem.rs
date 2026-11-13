//! The Lua class `zombie.characters.AttachedItems.AttachedItem`.
//!
//! One entry of a character's attached list: the location of the group and the item attached there (spec sim/inventory-engine.md CE4).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::character_calls::inventory;
use crate::support::host::{Host, fail};
use crate::support::item_lists::item_or_nil;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.characters.AttachedItems.AttachedItem";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "AttachedItem", LONG_NAME)
		.method("getItem", &[], "InventoryItem", |c| item_or_nil(c, Some(this_entry(c)?.1)))
		.method("getLocation", &[], "String", |c| {
			let (character, item) = this_entry(c)?;
			let inventory = inventory(c, character)?;
			let world = c.host.world()?;
			let items = world.items();
			items
				.attached_location_of(inventory, item)
				.map(|location| Return::Text(location.to_owned()))
				.ok_or_else(|| fail("the attached item is not on the list"))
		})
		.build()
}

fn this_entry(
	c: &Ctx<'_, '_>
) -> Result<(pz_entities::hecs::Entity, pz_items::inventory::ItemId), Exception> {
	match c.this()? {
		Target::AttachedEntry(character, item) => Ok((character, item)),
		_ => Err(fail("not an attached item")),
	}
}
