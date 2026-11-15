//! The Lua class `zombie.inventory.types.Clothing`: what a piece of clothing adds to an item is its look (spec: sim/inventory-engine.md CR7).

use std::rc::Rc;

use pz_items::clothing_cover::DefenseKind;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::Ctx;

use crate::support::builder::ClassBuilder;
use crate::support::clothing_members::clothing_members;
use crate::support::host::Host;
use crate::support::item_calls::{read_item, this_item};
use crate::support::item_creation_members::filter_members;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.inventory.types.Clothing";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "Clothing", LONG_NAME)
		.describe_as_item()
		.parent("InventoryItem")
		.method("getVisual", &[], "ItemVisual", |c| {
			let has_look = read_item(c, |item| item.visual().is_some())?;
			let item = this_item(c)?;
			let world = c.host.world()?;
			Ok(if has_look {
				c.host.object(&world, Target::ItemVisual(item))
			} else {
				Return::Null
			})
		})
		.method("getBiteDefense", &[], "float", |c| defense_of(c, DefenseKind::Bite))
		.method("getScratchDefense", &[], "float", |c| defense_of(c, DefenseKind::Scratch))
		.method("getBulletDefense", &[], "float", |c| defense_of(c, DefenseKind::Bullet))
		.method("getCurrentCondition", &[], "float", |c| {
			Ok(Return::Float(read_item(c, |item| item.condition().percent())?))
		})
		.method("getNbrOfCoveredParts", &[], "int", |c| {
			Ok(Return::Int(read_item(c, |item| item.facts().cover().covered_count() as i64)?))
		})
		.method("getClothingItem", &[], "ClothingItem", |c| {
			let has_file = read_item(c, |item| item.facts().clothing_item().is_some())?;
			let item = this_item(c)?;
			let world = c.host.world()?;
			Ok(if has_file {
				c.host.object(&world, Target::ClothingFile(item))
			} else {
				Return::Null
			})
		});
	filter_members(clothing_members(b)).build()
}

/// D1: the item's own defense of a kind, as its script gives it.
fn defense_of(
	c: &Ctx<'_, '_>,
	kind: DefenseKind,
) -> Result<Return, Exception> {
	Ok(Return::Float(read_item(c, |item| item.facts().cover().script_defense(kind))?))
}
