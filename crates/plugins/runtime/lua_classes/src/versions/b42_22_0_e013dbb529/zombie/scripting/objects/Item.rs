//! The Lua class `zombie.scripting.objects.Item`: one item script: the name of its type, the use delta of a drainable, the display name in the
//! language in force and the icon texture.

use std::rc::Rc;

use pz_data_items::items::KeyValue;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::client::item_book::icon_texture_name;
use crate::support::clothing_members::scaled_discomfort;
use crate::support::client::state_class::{StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.scripting.objects.Item";
pub const CLASS_NAME: &str = "Item";
/// The use delta of a script that does not set one (spec sim/items-containers.md, rule D1).
const DEFAULT_USE_DELTA: f32 = 0.03125;
const USE_DELTA_KEY: &str = "usedelta";
const DISCOMFORT_KEY: &str = "discomfortmodifier";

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
