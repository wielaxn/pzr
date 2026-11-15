//! The Lua class `zombie.core.skinnedmodel.visual.ItemVisual`: the look of a piece of clothing as an item (spec: sim/inventory-engine.md CR7).

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::colour_objects::{IMMUTABLE_COLOR_CLASS, make_colour};
use crate::support::host::{Host, fail};
use crate::support::params::{INT, class};
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.core.skinnedmodel.visual.ItemVisual";
const CLASS_NAME: &str = "ItemVisual";
/// A tint is opaque.
const OPAQUE: f32 = 1.0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, CLASS_NAME, LONG_NAME)
		.method("getTextureChoice", &[], "int", |c| {
			Ok(Return::Int(i64::from(visual_of(c, |visual| visual.texture_choice())?)))
		})
		.method("getBaseTexture", &[], "int", |c| {
			Ok(Return::Int(i64::from(visual_of(c, |visual| visual.base_texture())?)))
		})
		.method("getTint", &[class("ClothingItem")], IMMUTABLE_COLOR_CLASS, |c| {
			let [red, green, blue] = visual_of(c, |visual| visual.tint())?;
			Ok(make_colour(c.host.client(), IMMUTABLE_COLOR_CLASS, [red, green, blue, OPAQUE]))
		})
		.method("getClothingItem", &[], "ClothingItem", |c| {
			let Target::ItemVisual(item) = c.this()? else {
				return Err(fail("not an item look"));
			};
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::ClothingFile(item)))
		})
		// pzr:dev D307 a piece of clothing has no decal: the picture a decal T-shirt or a patch carries is not modelled
		.method("getDecal", &[class("ClothingItem")], "String", |_| Ok(Return::Null))
		.method("setBaseTexture", &[INT], "void", |c| {
			let position = c.int32(0);
			change(c, |visual| visual.set_base_texture(position))
		})
		.method("setTextureChoice", &[INT], "void", |c| {
			let position = c.int32(0);
			change(c, |visual| visual.set_texture_choice(position))
		})
		.method("setTint", &[class(IMMUTABLE_COLOR_CLASS)], "void", |c| {
			let raw = c.host_object_raw(0).ok_or_else(|| fail("the argument is not a colour"))?;
			let colour = c.host.client().colors.borrow().get(raw as usize).copied();
			let [red, green, blue, _] =
				colour.ok_or_else(|| fail("the colour is not of this client"))?;
			change(c, |visual| visual.set_tint([red, green, blue]))
		})
		.build()
}

/// Runs `change` on the look the call was made on.
fn change(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut pz_items::inventory::ItemVisual),
) -> Result<Return, Exception> {
	let Target::ItemVisual(item) = c.this()? else {
		return Err(fail("not an item look"));
	};
	let mut world = c.host.world_mut()?;
	let mut items = world.items_mut();
	let visual = items.item_mut(item).visual_mut().ok_or_else(|| fail("the item has no look"))?;
	change(visual);
	Ok(Return::Void)
}

/// What `read` makes of the look the call was made on.
fn visual_of<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&pz_items::inventory::ItemVisual) -> R,
) -> Result<R, Exception> {
	let Target::ItemVisual(item) = c.this()? else {
		return Err(fail("not an item look"));
	};
	let world = c.host.world()?;
	let items = world.items();
	let visual = items.item(item).visual().ok_or_else(|| fail("the item has no look"))?;
	Ok(read(visual))
}
