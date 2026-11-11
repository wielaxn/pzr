//! The global functions of the client: the text manager and texture lookups, the platform and mode answers of a client with no Steam, no
//! controller and no saved game, and the sizes of the map grid.
//!
//! spec/ui/textures.md X1, spec/ui/core-and-misc-api.md N1 and N2, spec/ui/joypad.md (the controller slots), spec/ui/element-tree.md T39, spec/data/map-files.md (the grid sizes).

use std::rc::Rc;

use pz_lua::{Exception, MethodDef, ParamType, Return, Value};

use crate::classes::zombie::core::core::core_object;
use crate::classes::zombie::core::textures::texture::CLASS_NAME as TEXTURE_CLASS;
use crate::support::client::ClientState;
use crate::support::client::item_book::icon_texture_name;
use crate::support::client::state_class::{StateClass, nothing, object};
use crate::support::client::user_files;
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, INT, TEXT};

/// The squares along one side of a map cell, of a chunk, and the chunks along one side of a cell.
const CELL_SIZE_IN_SQUARES: i64 = 256;
const CHUNK_SIZE_IN_SQUARES: i64 = 8;
const CELL_SIZE_IN_CHUNKS: i64 = 32;
/// How many local players a screen can be split between (spec/ui/boot-and-flow.md B22).
const MAX_ACTIVE_PLAYERS: i64 = 4;
/// The folder a texture name is looked up in when the plain lookup finds nothing (spec/ui/textures.md X2).
const TEXTURE_FOLDER: &str = "media/textures/";
const PICTURE_ENDING: &str = ".png";

pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	let client = host.client();
	let class = StateClass::<ClientState>::new(client, "ClientGlobals", "ClientGlobals")
		.static_fn("getTextManager", &[], "TextManager", |_| Ok(object("TextManager", 0)))
		.static_fn("getTimestampMs", &[], "long", |c| Ok(Return::Int(c.state.now_ms.get() as i64)))
		.static_fn("getCore", &[], "Core", |_| Ok(core_object()))
		.static_fn("getPerformance", &[], "PerformanceSettings", |_| {
			Ok(object("PerformanceSettings", 0))
		})
		.static_fn("getRenderer", &[], "SpriteRenderer", |_| Ok(object("SpriteRenderer", 0)))
		.static_fn("getScriptManager", &[], "ScriptManager", |_| Ok(object("ScriptManager", 0)))
		.static_fn("getTexture", &[TEXT], "Texture", |c| {
			Ok(texture_object(c.state, c.text(0).unwrap_or_default()))
		})
		.static_fn("tryGetTexture", &[TEXT], "Texture", |c| {
			let name = c.text(0).unwrap_or_default();
			let found = texture_object(c.state, name);
			if !matches!(found, Return::Null) || name.contains("..") {
				return Ok(found);
			}
			let ending = if name.ends_with(PICTURE_ENDING) {
				""
			} else {
				PICTURE_ENDING
			};
			Ok(texture_object(c.state, &format!("{TEXTURE_FOLDER}{name}{ending}")))
		})
		.static_fn("getItemTextureName", &[TEXT], "String", |c| {
			Ok(item_icon_name(c.state, c.text(0).unwrap_or_default())
				.map_or(Return::Null, Return::Text))
		})
		.static_fn("getItemTex", &[TEXT], "Texture", |c| {
			let Some(name) = item_icon_name(c.state, c.text(0).unwrap_or_default()) else {
				return Ok(Return::Null);
			};
			let found = texture_object(c.state, &name);
			if !matches!(found, Return::Null) {
				return Ok(found);
			}
			Ok(texture_object(c.state, &format!("{TEXTURE_FOLDER}{name}{PICTURE_ENDING}")))
		})
		.static_fn("useTextureFiltering", &[BOOLEAN], "void", |_| nothing())
		.static_fn("getISUIStackTrace", &[INT], "String", |_| Ok(Return::Null))
		.static_fn("isDemo", &[], "boolean", |_| Ok(Return::Bool(false)))
		// spec/ui/core-and-misc-api.md N1: a client is multiplayer only while connected to a server, and the menu is not
		.static_fn("isMultiplayer", &[], "boolean", |_| Ok(Return::Bool(false)))
		.static_fn("getSteamModeActive", &[], "boolean", |_| Ok(Return::Bool(false)))
		.static_fn("isSteamRunningOnSteamDeck", &[], "boolean", |_| Ok(Return::Bool(false)))
		// pzr:dev D163 the platform queries answer as the oracle's Linux desktop did (folder opening supported, public server list allowed)
		.static_fn("isDesktopOpenSupported", &[], "boolean", |_| Ok(Return::Bool(true)))
		.static_fn("isPublicServerListAllowed", &[], "boolean", |_| Ok(Return::Bool(true)))
		.static_fn("isSystemMacOS", &[], "boolean", |_| Ok(Return::Bool(false)))
		.static_fn("isSystemWindows", &[], "boolean", |_| Ok(Return::Bool(false)))
		.static_fn("getCellSizeInSquares", &[], "int", |_| Ok(Return::Int(CELL_SIZE_IN_SQUARES)))
		.static_fn("getChunkSizeInSquares", &[], "int", |_| Ok(Return::Int(CHUNK_SIZE_IN_SQUARES)))
		.static_fn("getCellSizeInChunks", &[], "int", |_| Ok(Return::Int(CELL_SIZE_IN_CHUNKS)))
		.static_fn("getFileReader", &[TEXT, BOOLEAN], "BufferedReader", |c| {
			let reader = user_files::open_reader(c.state, c.text(0).unwrap_or_default(), c.bool(1));
			Ok(reader.map_or(Return::Null, |reader| c.state.readers.make("BufferedReader", reader)))
		})
		.static_fn("getFileWriter", &[TEXT, BOOLEAN, BOOLEAN], "LuaFileWriter", |c| {
			let name = c.text(0).unwrap_or_default();
			let writer = user_files::open_writer(c.state, name, c.bool(1), c.bool(2));
			Ok(writer.map_or(Return::Null, |writer| c.state.writers.make("LuaFileWriter", writer)))
		})
		.static_fn("cacheFileExists", &[TEXT], "boolean", |c| {
			Ok(Return::Bool(user_files::exists(c.state, c.text(0).unwrap_or_default())))
		})
		.static_fn("typeof", &[ParamType::Object], "String", |c| {
			Ok(Return::Text(match c.value(0) {
				Some(Value::Object(object)) => c.lua().class_name_of(&object),
				Some(Value::Table(_)) => "table".to_string(),
				Some(Value::Function(_)) => "function".to_string(),
				Some(Value::Number(_)) => "number".to_string(),
				Some(Value::Bool(_)) => "boolean".to_string(),
				Some(Value::Str(_)) => "string".to_string(),
				_ => "nil".to_string(),
			}))
		})
		.static_fn("transformIntoKahluaTable", &[ParamType::Object], "KahluaTable", |c| {
			let Some(Value::Object(map)) = c.value(0) else {
				return Ok(Return::Null);
			};
			let pairs = c.state.maps.with_raw(c.lua(), map.bits.raw, |pairs| pairs.clone());
			let Some(pairs) = pairs else {
				return Ok(Return::Null);
			};
			let table = c.lua().create_table();
			for (key, value) in &pairs {
				table.set(key, value).map_err(|why| Exception(why.to_string()))?;
			}
			Ok(Return::Value(Value::Table(table)))
		})
		.static_fn("getPlayer", &[], "IsoPlayer", |_| Ok(Return::Null))
		.static_fn("getMaxActivePlayers", &[], "int", |_| Ok(Return::Int(MAX_ACTIVE_PLAYERS)));
	class.build().statics
}

/// The texture object for a name, or nil when the install has no such texture (spec/ui/textures.md X1).
fn texture_object(
	state: &ClientState,
	name: &str,
) -> Return {
	match state.textures.borrow_mut().object_for(name) {
		Some(object_id) => object(TEXTURE_CLASS, object_id as u64),
		None => Return::Null,
	}
}

/// X18: the name of the texture of an item's icon, or none for a type that is not an item or has no icon. The palette suffix of clothing items that
/// have palette choices is not added yet.
fn item_icon_name(
	state: &ClientState,
	full_type: &str,
) -> Option<String> {
	let items = state.items.borrow();
	icon_texture_name(items.script(items.position_of(full_type)?)?)
}
