//! The table `getMapInfo(folder)` answers: what a map folder's `map.info` says, with the title and description of the language in force over it
//! (spec/ui/core-and-misc-api.md N12, spec/data/translations.md P1).

use std::path::Path;

use pz_data::json::{JsonValue, read_object};
use pz_data_maps::info::{MapInfo, read_map_info};
use pz_data_text::translations::language::language_stack;
use pz_lua::{Exception, HOST_OBJECT_KIND, HandleBits, Lua, Value};

use super::ClientState;
use super::map_folders::{MAP_SEPARATOR, MAPS_FOLDER};
use crate::classes::zombie::core::textures::texture::CLASS_NAME as TEXTURE_CLASS;

/// The file that makes a folder a map.
const MAP_INFO_FILE: &str = "map.info";
/// The picture of the spawn screen's map, when the folder has one.
const SPAWN_SELECT_PYRAMID: &str = "spawnSelectImagePyramid.zip";
/// The picture the map list shows, when the folder has one.
const THUMBNAIL: &str = "thumb.png";
/// Where the translation files of the languages are, below the install.
const TRANSLATE_FOLDER: &str = "media/lua/shared/Translate";

/// The folder `getMapInfo` looks at: the text up to the first `;`.
fn folder_of(argument: &str) -> &str {
	argument.split(MAP_SEPARATOR).next().unwrap_or_default().trim()
}

fn failure(why: impl ToString) -> Exception {
	Exception(why.to_string())
}

/// The table of a map folder, or nil when the folder is not a map of the install.
pub fn map_info_value(
	state: &ClientState,
	lua: &Lua,
	argument: &str,
) -> Result<Value, Exception> {
	let Some(install) = state.install.borrow().clone() else {
		return Ok(Value::Nil);
	};
	let folder = folder_of(argument);
	let directory = install.join(MAPS_FOLDER).join(folder);
	let Ok(text) = std::fs::read_to_string(directory.join(MAP_INFO_FILE)) else {
		return Ok(Value::Nil);
	};
	let mut info = read_map_info(&text);
	apply_translation(state, &install, folder, &mut info);
	let table = lua.create_table();
	fill_table(state, lua, &table, folder, &directory, &info)?;
	Ok(Value::Table(table))
}

/// The title and description of the translation file of the folder replace the `map.info` ones; a language later in the stack wins, a missing key keeps
/// the value below it.
fn apply_translation(
	state: &ClientState,
	install: &Path,
	folder: &str,
	info: &mut MapInfo,
) {
	let texts = state.texts.borrow();
	let stack = language_stack(texts.languages(), &texts.selected_name());
	for language in stack {
		let path = install.join(TRANSLATE_FOLDER).join(&language).join(format!("{folder}.json"));
		let Some(pairs) = std::fs::read_to_string(path).ok().and_then(|t| read_object(&t).ok())
		else {
			continue;
		};
		for (key, value) in pairs {
			if let JsonValue::Text(text) = value {
				match key.as_str() {
					"title" => info.title = Some(text),
					"description" => info.description = Some(text),
					_ => {}
				}
			}
		}
	}
}

/// Writes the keys the map has: a key with no value is absent. The `lots` table never holds more than one folder: the last one named (Q210).
fn fill_table(
	state: &ClientState,
	lua: &Lua,
	table: &pz_lua::Table,
	folder: &str,
	directory: &Path,
	info: &MapInfo,
) -> Result<(), Exception> {
	let set = |key: &str, value: Value| table.set_str(key, &value).map_err(failure);
	set("dir", Value::text(&directory.to_string_lossy()))?;
	let lots = lua.create_table();
	if let Some(last) = info.lots.last() {
		lots.set(&Value::Number(1.0), &Value::text(last)).map_err(failure)?;
	}
	set("lots", Value::Table(lots))?;
	for (key, value) in [("title", &info.title), ("description", &info.description)] {
		if let Some(text) = value {
			set(key, Value::text(text))?;
		}
	}
	for (key, value) in [("zoomX", info.zoom_x), ("zoomY", info.zoom_y), ("zoomS", info.zoom_s)] {
		if let Some(number) = value {
			set(key, Value::Number(number))?;
		}
	}
	if let Some(text) = &info.demo_video {
		set("demoVideo", Value::text(text))?;
	}
	if let Some(text) = &info.only_for_game_mode {
		set("only_for_game_mode", game_mode_object(lua, text))?;
	}
	let pyramid = directory.join(SPAWN_SELECT_PYRAMID);
	if pyramid.is_file() {
		set("spawnSelectImagePyramid", Value::text(&pyramid.to_string_lossy()))?;
	}
	if let Some(thumbnail) = thumbnail_texture(state, lua, folder)? {
		set("thumb", thumbnail)?;
	}
	Ok(())
}

/// The game mode a map is for, as the game mode object the screens compare with the mode of the world; the text of a mode this build has no object for stays
/// text. The file writes the name in capitals (`SANDBOX`).
fn game_mode_object(
	lua: &Lua,
	text: &str,
) -> Value {
	let mut letters = text.chars();
	let canonical: String = letters
		.next()
		.map(|first| first.to_uppercase().chain(letters.flat_map(char::to_lowercase)).collect())
		.unwrap_or_default();
	lua.java_enum_value("GameMode", &canonical).unwrap_or_else(|_| Value::text(text))
}

/// The map list's picture as a texture object (the table holds the texture, not its name), when the folder has one the install lists.
fn thumbnail_texture(
	state: &ClientState,
	lua: &Lua,
	folder: &str,
) -> Result<Option<Value>, Exception> {
	let name = format!("{MAPS_FOLDER}/{folder}/{THUMBNAIL}");
	let Some(object) = state.textures.borrow_mut().object_for(&name) else {
		return Ok(None);
	};
	let bits = HandleBits {
		raw: object as u64,
		kind: HOST_OBJECT_KIND,
	};
	lua.make_object(bits, TEXTURE_CLASS).map(Some).map_err(failure)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_folder_is_the_text_up_to_the_first_semicolon() {
		assert_eq!(folder_of("Muldraugh, KY;Rosewood, KY"), "Muldraugh, KY");
		assert_eq!(folder_of(" Muldraugh, KY "), "Muldraugh, KY");
		assert_eq!(folder_of(""), "");
	}
}
