//! The members of an item that say what it is: its type, its names, its category, its id and what its script says about it
//! (spec: sim/inventory-engine.md CR1, CR3, CR4).

use pz_lua::{Exception, Return};

use crate::support::builder::Ctx;
use crate::support::host::fail;

use crate::support::builder::ClassBuilder;
use crate::support::item_calls::{read_item, text_or_nil, this_item};
use crate::support::item_names::{display_name, item_name};
use crate::support::params::{INT, TEXT, class, nothing};

/// The mod data key that holds the item's tooltip: setting the tooltip writes it there too.
const TOOLTIP_MOD_DATA_KEY: &str = "Tooltip";

/// Adds `getModule`, `getType`, `getFullType`, `getName`, `setName`, `getDisplayName`, `getDisplayCategory`, `getCategory`'s neighbours
/// `getID`, `getKeyId`, `getTooltip`, `isCookable` and `isInitialised`.
pub fn identity_members(b: ClassBuilder) -> ClassBuilder {
	let b = type_members(b);
	let b = name_members(b);
	script_members(b)
}

fn type_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getModule", &[], "String", |c| {
		Ok(Return::Text(read_item(c, |item| item.module().to_owned())?))
	})
	.method("getType", &[], "String", |c| {
		Ok(Return::Text(read_item(c, |item| item.type_name().to_owned())?))
	})
	.method("getFullType", &[], "String", |c| {
		Ok(Return::Text(read_item(c, |item| item.full_type().to_owned())?))
	})
	.method("getID", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_item(c, |item| item.game_id())?)))
	})
	.method("getKeyId", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_item(c, |item| item.fields().key_id())?)))
	})
	.method("setKeyId", &[INT], "void", |c| {
		let item = this_item(c)?;
		let key_id = c.int32(0);
		c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_key_id(key_id);
		nothing()
	})
}

fn item_name_text(c: &Ctx<'_, '_>) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	Ok(Return::Text(item_name(c.host, &world, item)))
}

fn name_members(b: ClassBuilder) -> ClassBuilder {
	// pzr:dev D437 the name of an item asked for a player is the same text as its name asked for none: whether the stock's differs by player is not measured
	b.method("getName", &[], "String", item_name_text)
		.method("getName", &[class("IsoPlayer")], "String", item_name_text)
		.method("getDisplayName", &[], "String", |c| {
			let item = this_item(c)?;
			let world = c.host.world()?;
			let items = world.items();
			let shown = items.item(item);
			let own = shown.fields().name().map(str::to_owned);
			Ok(Return::Text(own.unwrap_or_else(|| display_name(c.host, shown))))
		})
		.method("setName", &[TEXT], "void", |c| {
			let item = this_item(c)?;
			let name = c.text(0)?.to_owned();
			c.host.world_mut()?.items_mut().item_mut(item).fields_mut().set_name(name);
			nothing()
		})
}

fn script_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getDisplayCategory", &[], "String", |c| {
		Ok(Return::Text(read_item(c, |item| item.facts().display_category().to_owned())?))
	})
	.method("getTooltip", &[], "String", |c| {
		read_item(c, |item| text_or_nil(item.fields().tooltip()))
	})
	.method("setTooltip", &[TEXT], "void", |c| {
		let item = this_item(c)?;
		let tooltip = c.text(0)?.to_owned();
		let mut world = c.host.world_mut()?;
		let mut items = world.items_mut();
		items.item_mut(item).fields_mut().set_tooltip(Some(tooltip.clone()));
		drop(items);
		drop(world);
		let table = c.host.item_mod_data(c.lua(), item)?;
		table
			.set_str(TOOLTIP_MOD_DATA_KEY, &pz_lua::Value::text(&tooltip))
			.map_err(|e| fail(e.to_string()))?;
		nothing()
	})
	.method("isCookable", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.facts().is_cookable())?))
	})
	.method("isInitialised", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.fields().is_initialised())?))
	})
}
