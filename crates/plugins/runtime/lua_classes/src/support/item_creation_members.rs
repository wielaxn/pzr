//! The members of items that the creation functions write and the interface reads (spec: sim/item-oncreate.md Lua-visible API): colour, custom
//! name, model index and the models, the nutrition of a food and its base hunger and custom weight, the recipes and lock of a piece of
//! literature, the used delta of a worn filter.

use pz_lua::{Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::client::colour_objects::{COLOR_CLASS, COLOR_INFO_CLASS, WHITE, make_colour};
use crate::support::host::fail;
use crate::support::item_calls::{read_item, text_or_nil, this_item};
use crate::support::params::{BOOLEAN, FLOAT, INT, class, nothing};

/// The mod data keys a creation function writes to override the models the script names.
const STATIC_MODEL_KEY: &str = "staticModel";
const WORLD_STATIC_MODEL_KEY: &str = "worldStaticModel";
/// The class of the lists a piece of literature gives.
const LIST_CLASS: &str = "ArrayList";

/// `InventoryItem`: the colour, the custom-name mark, the model index, the models and the world scale.
pub fn look_members(b: ClassBuilder) -> ClassBuilder {
	let b = colour_members(b);
	let b = display_colour_members(b);
	let b = mark_members(b);
	model_members(b)
}

fn colour_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getColorRed", &[], "float", |c| colour_channel(c, 0))
		.method("getColorGreen", &[], "float", |c| colour_channel(c, 1))
		.method("getColorBlue", &[], "float", |c| colour_channel(c, 2))
		.method("setColorRed", &[FLOAT], "void", |c| set_colour_channel(c, 0))
		.method("setColorGreen", &[FLOAT], "void", |c| set_colour_channel(c, 1))
		.method("setColorBlue", &[FLOAT], "void", |c| set_colour_channel(c, 2))
}

fn set_colour_channel(
	c: &Ctx<'_, '_>,
	channel: usize,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let level = c.float32(0);
	let mut world = c.host.world_mut()?;
	let mut items = world.items_mut();
	let fields = items.item_mut(item).creation_mut();
	let mut colour = fields.colour();
	colour[channel] = level;
	fields.set_colour(colour);
	nothing()
}

/// A tint is opaque.
const OPAQUE: f32 = 1.0;

/// `getColorInfo`, `getColor` and `setColor`: the colour a function set, else the tint of a piece of clothing, else white (measured:
/// tests/oracle/items/s1_item_look.lua). Each call makes a new colour object, and changing it does not change the item.
fn display_colour_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getColorInfo", &[], COLOR_INFO_CLASS, |c| {
		let colour = display_colour(c)?;
		Ok(make_colour(c.host.client(), COLOR_INFO_CLASS, colour))
	})
	.method("getColor", &[], COLOR_CLASS, |c| {
		let colour = display_colour(c)?;
		Ok(make_colour(c.host.client(), COLOR_CLASS, colour))
	})
	.method("setColor", &[class(COLOR_CLASS)], "void", |c| {
		let item = this_item(c)?;
		let raw = c.host_object_raw(0).ok_or_else(|| fail("the argument is not a colour"))?;
		let colour = c.host.client().colors.borrow().get(raw as usize).copied();
		let colour = colour.ok_or_else(|| fail("the colour is not of this client"))?;
		c.host.world_mut()?.items_mut().item_mut(item).creation_mut().set_display_colour(colour);
		nothing()
	})
}

fn display_colour(c: &Ctx<'_, '_>) -> Result<[f32; 4], Exception> {
	read_item(c, |item| {
		item.creation().display_colour().unwrap_or_else(|| {
			item.visual().map_or(WHITE, |visual| {
				let [red, green, blue] = visual.tint();
				[red, green, blue, OPAQUE]
			})
		})
	})
}

fn colour_channel(
	c: &Ctx<'_, '_>,
	channel: usize,
) -> Result<Return, Exception> {
	Ok(Return::Float(read_item(c, |item| item.creation().colour()[channel])?))
}

fn mark_members(b: ClassBuilder) -> ClassBuilder {
	b.method("isCustomColor", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.creation().is_custom_colour())?))
	})
	.method("setCustomColor", &[BOOLEAN], "void", |c| {
		let item = this_item(c)?;
		let custom = c.bool(0);
		c.host.world_mut()?.items_mut().item_mut(item).creation_mut().set_custom_colour(custom);
		nothing()
	})
	.method("isCustomName", &[], "boolean", |c| {
		Ok(Return::Bool(read_item(c, |item| item.creation().is_custom_name())?))
	})
	.method("setCustomName", &[BOOLEAN], "void", |c| {
		let item = this_item(c)?;
		let custom = c.bool(0);
		c.host.world_mut()?.items_mut().item_mut(item).creation_mut().set_custom_name(custom);
		nothing()
	})
}

fn model_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getModelIndex", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_item(c, |item| item.creation().model_index())?)))
	})
	.method("setModelIndex", &[INT], "void", |c| {
		let item = this_item(c)?;
		let index = c.int32(0);
		c.host.world_mut()?.items_mut().item_mut(item).creation_mut().set_model_index(index);
		nothing()
	})
	.method("getStaticModel", &[], "String", |c| {
		if let Some(own) = model_set_by_function(c, STATIC_MODEL_KEY)? {
			return Ok(Return::Text(own));
		}
		read_item(c, |item| {
			text_or_nil(item.facts().models().static_model(item.creation().model_index()))
		})
	})
	.method("getWorldStaticModel", &[], "String", |c| {
		if let Some(own) = model_set_by_function(c, WORLD_STATIC_MODEL_KEY)? {
			return Ok(Return::Text(own));
		}
		read_item(c, |item| {
			text_or_nil(item.facts().models().world_static_model(item.creation().model_index()))
		})
	})
	.method("setWorldScale", &[FLOAT], "void", |c| {
		let item = this_item(c)?;
		let scale = c.float32(0);
		c.host.world_mut()?.items_mut().item_mut(item).creation_mut().set_world_scale(scale);
		nothing()
	})
}

/// The model a creation function wrote to the item's mod data, which the model getters answer before the script's model.
fn model_set_by_function(
	c: &Ctx<'_, '_>,
	key: &str,
) -> Result<Option<String>, Exception> {
	let item = this_item(c)?;
	let table = c.host.item_mod_data(c.lua(), item)?;
	let value = table.get_str(key).map_err(|e| fail(e.to_string()))?;
	Ok(value.as_text())
}

/// `Food`: nutrition, base hunger and the custom weight flag.
pub fn nutrition_members(b: ClassBuilder) -> ClassBuilder {
	let b = nutrition_reads(b);
	let b = nutrition_writes(b);
	weight_members(b)
}

fn food_number(
	c: &Ctx<'_, '_>,
	read: impl Fn(&pz_items::food::Food) -> f32,
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let world = c.host.world()?;
	let items = world.items();
	let food = items.item(item).food().ok_or_else(|| fail("the item is not food"))?;
	Ok(Return::Float(read(food)))
}

fn change_food(
	c: &Ctx<'_, '_>,
	change: impl FnOnce(&mut pz_items::food::Food),
) -> Result<Return, Exception> {
	let item = this_item(c)?;
	let mut world = c.host.world_mut()?;
	let mut items = world.items_mut();
	let food = items.item_mut(item).food_mut().ok_or_else(|| fail("the item is not food"))?;
	change(food);
	nothing()
}

fn nutrition_reads(b: ClassBuilder) -> ClassBuilder {
	b.method("getCalories", &[], "float", |c| food_number(c, |f| f.calories()))
		.method("getCarbohydrates", &[], "float", |c| food_number(c, |f| f.carbohydrates()))
		.method("getLipids", &[], "float", |c| food_number(c, |f| f.lipids()))
		.method("getProteins", &[], "float", |c| food_number(c, |f| f.proteins()))
		.method("getBaseHunger", &[], "float", |c| food_number(c, |f| f.base_hunger()))
		.method("getOffAge", &[], "float", |c| food_number(c, |f| f.stale_age_days()))
		.method("getOffAgeMax", &[], "float", |c| food_number(c, |f| f.rotten_age_days()))
}

fn nutrition_writes(b: ClassBuilder) -> ClassBuilder {
	b.method("setCalories", &[FLOAT], "void", |c| change_food(c, |f| f.set_calories(c.float32(0))))
		.method("setCarbohydrates", &[FLOAT], "void", |c| {
			change_food(c, |f| f.set_carbohydrates(c.float32(0)))
		})
		.method("setLipids", &[FLOAT], "void", |c| change_food(c, |f| f.set_lipids(c.float32(0))))
		.method("setProteins", &[FLOAT], "void", |c| {
			change_food(c, |f| f.set_proteins(c.float32(0)))
		})
		.method("setBaseHunger", &[FLOAT], "void", |c| {
			change_food(c, |f| f.set_base_hunger(c.float32(0)))
		})
}

fn weight_members(b: ClassBuilder) -> ClassBuilder {
	b.method("setCustomWeight", &[BOOLEAN], "void", |c| {
		change_food(c, |f| f.set_custom_weight(c.bool(0)))
	})
	.method("isCustomWeight", &[], "boolean", |c| {
		let item = this_item(c)?;
		let world = c.host.world()?;
		let items = world.items();
		let food = items.item(item).food().ok_or_else(|| fail("the item is not food"))?;
		Ok(Return::Bool(food.is_custom_weight()))
	})
}

/// `Literature`: the recipes the item teaches and the text it is locked by.
pub fn literature_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getLearnedRecipes", &[], "List", |c| {
		let recipes =
			read_item(c, |item| item.creation().learned_recipes().map(<[String]>::to_vec))?;
		let Some(recipes) = recipes else {
			return Ok(Return::Null);
		};
		let texts = recipes.iter().map(|recipe| pz_lua::Value::text(recipe)).collect();
		Ok(c.host.client().lists.make(LIST_CLASS, texts))
	})
	.method("getLockedBy", &[], "String", |c| {
		read_item(c, |item| text_or_nil(item.creation().locked_by()))
	})
}

/// `Clothing`: how much of a worn filter is used up.
pub fn filter_members(b: ClassBuilder) -> ClassBuilder {
	b.method("getUsedDelta", &[], "float", |c| {
		Ok(Return::Float(read_item(c, |item| item.creation().used_delta())?))
	})
	.method("setUsedDelta", &[FLOAT], "void", |c| {
		let item = this_item(c)?;
		let delta = c.float32(0);
		c.host.world_mut()?.items_mut().item_mut(item).creation_mut().set_used_delta(delta);
		nothing()
	})
}
