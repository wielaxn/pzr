//! The texture of an item's icon (spec/ui/textures.md X1, X2, X18): looked up by the item's full type for the global `getItemTex` and for an item in a
//! container for its own `getTex`.

use pz_lua::Return;

use super::ClientState;
use super::item_book::icon_texture_name;
use super::state_class::object;
use crate::classes::zombie::core::textures::texture::CLASS_NAME as TEXTURE_CLASS;

/// The folder a texture name is looked up in when the plain lookup finds nothing (spec/ui/textures.md X2).
const TEXTURE_FOLDER: &str = "media/textures/";
const PICTURE_ENDING: &str = ".png";

/// The texture object for a name, or nil when the install has no such texture (spec/ui/textures.md X1).
pub fn texture_object(
	state: &ClientState,
	name: &str,
) -> Return {
	match state.textures.borrow_mut().object_for(name) {
		Some(object_id) => object(TEXTURE_CLASS, object_id as u64),
		None => Return::Null,
	}
}

/// The number of the texture object of an item type's icon (X18), looked up as [`item_icon_texture`] does; none when the type is not an item. An item whose icon the
/// install does not have shows a question mark (the make-up, wound and body bandage items: tests/oracle/ui/probes/W_wear_ui.lua, run `wearui`).
pub fn item_icon_object(
	state: &ClientState,
	full_type: &str,
) -> Option<usize> {
	let is_item = {
		let items = state.items.borrow();
		items.position_of(full_type).is_some()
	};
	if !is_item {
		return None;
	}
	let name = item_icon_name(state, full_type);
	let mut textures = state.textures.borrow_mut();
	name.and_then(|name| {
		textures
			.object_for(&name)
			.or_else(|| textures.object_for(&format!("{TEXTURE_FOLDER}{name}{PICTURE_ENDING}")))
	})
	.or_else(|| textures.object_for(MISSING_ICON_TEXTURE))
}

/// The texture an item with no icon picture shows.
const MISSING_ICON_TEXTURE: &str = "Question_On";

/// X18: the name of the texture of an item's icon, or none for a type that is not an item or has no icon. The palette suffix of clothing items that
/// have palette choices is not added yet.
pub fn item_icon_name(
	state: &ClientState,
	full_type: &str,
) -> Option<String> {
	let items = state.items.borrow();
	icon_texture_name(items.script(items.position_of(full_type)?)?)
}

/// X18: the icon texture of the item type, or nil; a name the plain lookup does not know is looked up under the texture folder too.
pub fn item_icon_texture(
	state: &ClientState,
	full_type: &str,
) -> Return {
	item_icon_object(state, full_type)
		.map_or(Return::Null, |object_id| object(TEXTURE_CLASS, object_id as u64))
}
