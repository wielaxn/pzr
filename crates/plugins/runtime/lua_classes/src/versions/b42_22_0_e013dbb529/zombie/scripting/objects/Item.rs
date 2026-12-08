//! The Lua class `zombie.scripting.objects.Item`: one item script: the name of its type, the use delta of a drainable, whether it cannot be eaten, the
//! display name in the language in force and the icon texture.

use std::rc::Rc;

use pz_data_items::items::{KeyValue, RecipeValues};
use pz_lua::{ClassDef, Exception, ParamType, Return};

use crate::support::client::item_book::icon_texture_name;
use crate::support::client::state_class::{Cx, StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::clothing_members::scaled_discomfort;
use crate::support::host::Host;
use crate::support::weapon_script_members::{category_key, category_keys};

pub const LONG_NAME: &str = "zombie.scripting.objects.Item";
pub const CLASS_NAME: &str = "Item";
/// The use delta of a script that does not set one (spec sim/items-containers.md, rule D1).
const DEFAULT_USE_DELTA: f32 = 0.03125;
const USE_DELTA_KEY: &str = "usedelta";
const DISCOMFORT_KEY: &str = "discomfortmodifier";
const CANT_EAT_KEY: &str = "canteat";
const CATEGORIES_KEY: &str = "categories";
/// The item type of a script that names none (a plain item).
const PLAIN_ITEM_TYPE: &str = "base:normal";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getFullName", &[], "String", |c| {
			let items = c.state.items.borrow();
			let script = items
				.script(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
			Ok(Return::Text(script.full_type()))
		})
		.method("getDisplayName", &[], "String", |c| {
			let items = c.state.items.borrow();
			let script = items
				.script(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
			let full_type = script.full_type();
			// N1, N3: the text of the item name table, else the script's `DisplayName`, else the full type; an empty text gives the full type.
			let name = c
				.state
				.texts
				.borrow()
				.translator()
				.item_name_from_full_type(&full_type, &|_: &str| {
					script.display_name_key().map(str::to_owned)
				});
			Ok(Return::Text(name.filter(|text| !text.is_empty()).unwrap_or(full_type)))
		})
		.method("getIconsForTexture", &[], "ArrayList", |c| {
			let items = c.state.items.borrow();
			let script = items
				.script(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
			let icons = script.icons_for_texture();
			// X23: nil when the script lists none.
			Ok(if icons.is_empty() {
				Return::Null
			} else {
				let names = icons.iter().map(|icon| pz_lua::Value::text(icon)).collect();
				c.state.lists.make("ArrayList", names)
			})
		})
		.method("getNormalTexture", &[], "Texture", |c| {
			let items = c.state.items.borrow();
			let script = items
				.script(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
			let object = icon_texture_name(script)
				.and_then(|name| c.state.textures.borrow_mut().object_for(&name));
			Ok(object.map_or(Return::Null, object_of_texture))
		})
		// No item script of the build sets the key (measured over all 5,092 scripts: weapon.equip.menu.002), so the answer is always nothing.
		.method("getReplaceWhenUnequip", &[], "String", |_| Ok(Return::Null))
		.method("getLuaCreate", &[], "String", |c| {
			let items = c.state.items.borrow();
			let script = items
				.script(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
			Ok(script
				.key_text("oncreate")
				.map_or(Return::Null, |name| Return::Text(name.to_owned())))
		})
		.method("getUseDelta", &[], "float", |c| {
			let items = c.state.items.borrow();
			let script = items
				.script(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
			let delta = match script.key_value(USE_DELTA_KEY) {
				Some(KeyValue::Number(value)) => *value,
				Some(KeyValue::Integer(value)) => *value as f32,
				_ => DEFAULT_USE_DELTA,
			};
			Ok(Return::Float(delta))
		})
		.method("isCantEat", &[], "boolean", |c| {
			let items = c.state.items.borrow();
			let script = items
				.script(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
			Ok(Return::Bool(matches!(
				script.key_value(CANT_EAT_KEY),
				Some(KeyValue::Boolean(true))
			)))
		})
		.describe(|state, raw| {
			let items = state.items.borrow();
			items.script(raw as usize).map_or_else(String::new, |script| {
				format!(
					"Item{{Module: {}, Name:{}, ItemType:{}}}",
					script.module(),
					script.name(),
					script.item_type().unwrap_or(PLAIN_ITEM_TYPE)
				)
			})
		})
		.method("getWorldStaticModel", &[], "String", |c| {
			let items = c.state.items.borrow();
			let script = items
				.script(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
			Ok(script.world_static_model().map_or(Return::Null, |name| Return::Text(name.to_owned())))
		})
		.method("isItemType", &[ParamType::Object], "boolean", |c| {
			let wanted = c.constant_text(0).unwrap_or_default();
			let items = c.state.items.borrow();
			let script = items
				.script(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
			Ok(Return::Bool(script.item_type().unwrap_or(PLAIN_ITEM_TYPE) == wanted))
		})
		// weapon-melee WM16 (d): true when the script's `Categories` list holds the category
		.method("containsWeaponCategory", &[ParamType::Object], "boolean", |c| {
			let wanted = c.constant_text(0).unwrap_or_default();
			let items = c.state.items.borrow();
			let script = items
				.script(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
			let listed = category_keys(script.key_value(CATEGORIES_KEY));
			Ok(Return::Bool(listed.contains(&category_key(&wanted))))
		})
		.method("getUsedInRecipes", &[], "ArrayList", used_in_recipes)
		.method("getUsedInRecipes", &[ParamType::Object], "ArrayList", used_in_recipes)
		.method("isUsedInBuildRecipes", &[], "boolean", |c| recipe_flag(c, |values| values.used_in_build))
		.method("isUsedInBuildRecipes", &[ParamType::Object], "boolean", |c| recipe_flag(c, |values| values.used_in_build))
		.method("hasResearchableRecipes", &[], "boolean", |c| recipe_flag(c, |values| !values.researchable.is_empty()))
		.method("getDiscomfortModifier", &[], "float", |c| {
			let items = c.state.items.borrow();
			let script = items
				.script(c.this_raw()? as usize)
				.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
			let file_number = match script.key_value(DISCOMFORT_KEY) {
				Some(KeyValue::Number(value)) => *value,
				Some(KeyValue::Integer(value)) => *value as f32,
				_ => 0.0,
			};
			Ok(Return::Float(scaled_discomfort(file_number)))
		})
		.build()
}

fn object_of_texture(object_id: usize) -> Return {
	object("Texture", object_id as u64)
}

/// A value of the craft recipes linking (craft-recipes.md U1 to U7) of the script this call was made on.
fn recipe_flag(
	c: &Cx<'_, '_, ClientState>,
	read: impl FnOnce(&RecipeValues) -> bool,
) -> Result<Return, Exception> {
	let items = c.state.items.borrow();
	let script = items
		.script(c.this_raw()? as usize)
		.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
	Ok(Return::Bool(read(script.recipe_values())))
}

// pzr:dev D748 the recipes an item is used in are the same for every character: no recipe is hidden from a character that has not learned it (the stock's lists with a fresh character equal the file-level ones)
/// `getUsedInRecipes`: the names of the recipes that take the item, in the linking order (U1).
fn used_in_recipes(
	c: &Cx<'_, '_, ClientState>,
) -> Result<Return, Exception> {
	let items = c.state.items.borrow();
	let script = items
		.script(c.this_raw()? as usize)
		.ok_or_else(|| Exception("the item script is not part of this client".into()))?;
	let names = script.recipe_values().used_in.iter().map(|name| pz_lua::Value::text(name)).collect();
	Ok(c.state.lists.make("ArrayList", names))
}
