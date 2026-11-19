//! The Lua class `zombie.core.skinnedmodel.population.ClothingItem`: the clothing file a piece of clothing is made from, as far as an item shows it
//! (spec: data/clothing-outfits.md; sim/inventory-engine.md CR7).

use std::rc::Rc;

use pz_lua::{ClassDef, Return, Value};
use pz_items::logic::clothing_looks::ClothingLook;

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::host::{Host, fail};
use crate::support::item_calls::text_or_nil;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.core.skinnedmodel.population.ClothingItem";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ClothingItem", LONG_NAME)
		.method("getName", &[], "String", |c| Ok(text_or_nil(file_name(c)?.as_deref())))
		.method("getAllowRandomTint", &[], "boolean", |c| {
			Ok(Return::Bool(look_of_file(c)?.is_some_and(|look| look.allow_random_tint)))
		})
		.method("hasModel", &[], "boolean", |c| {
			Ok(Return::Bool(look_of_file(c)?.is_some_and(|look| look.has_model)))
		})
		.method("getBaseTextures", &[], "ArrayList", |c| {
			let names = look_of_file(c)?.map(|look| look.base_textures).unwrap_or_default();
			Ok(text_list(c, &names))
		})
		.method("getTextureChoices", &[], "ArrayList", |c| {
			let names = look_of_file(c)?.map(|look| look.texture_choices).unwrap_or_default();
			Ok(text_list(c, &names))
		})
		.build()
}

/// The name of the clothing file the method was called on: the item's own, or the one its script puts on the character while the item is in a hand.
fn file_name(c: &Ctx<'_, '_>) -> Result<Option<String>, pz_lua::Exception> {
	let Target::ClothingFile(item) = c.this()? else {
		return Err(fail("not a clothing file"));
	};
	let world = c.host.world()?;
	let items = world.items();
	let facts = items.item(item).facts();
	let in_hand = items.hand_holding(item).and_then(|hand| facts.hand_replacement(hand));
	Ok(in_hand.or(facts.clothing_item()).map(str::to_owned))
}

/// What the clothing file the method was called on says; none for a file the install does not have.
fn look_of_file(c: &Ctx<'_, '_>) -> Result<Option<ClothingLook>, pz_lua::Exception> {
	let Some(name) = file_name(c)? else {
		return Ok(None);
	};
	let world = c.host.world()?;
	let data = world.item_data().map_err(fail)?;
	Ok(data.clothing.get(&name))
}

/// A list of the texts as Lua gets it.
fn text_list(
	c: &Ctx<'_, '_>,
	names: &[String],
) -> Return {
	c.host.client().lists.make("ArrayList", names.iter().map(|name| Value::text(name)).collect())
}
