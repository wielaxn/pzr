//! The global functions that test files and run a game file again: `fileExists`, `checkSaveFolderExists`, `sanitizeWorldName` and `reloadLuaFile`
//! (spec/ui/core-and-misc-api.md N13). Mods are not looked up yet: only the installed game's files exist.

use std::rc::Rc;

use pz_lua::{Exception, MethodDef, Return};

use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, save_folders};
use crate::support::host::Host;
use crate::support::params::TEXT;

/// The characters a world name loses, and the one a space becomes (N13).
const REMOVED_NAME_CHARACTERS: [char; 8] = ['/', '\\', '?', '*', '<', '>', ':', '|'];
const SPACE_REPLACEMENT: char = '_';
/// A path that climbs out of the install is refused.
const PARENT_PATH: &str = "..";

pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	let class = StateClass::<ClientState>::new(host.client(), "FileGlobals", "FileGlobals")
		.static_fn("fileExists", &[TEXT], "boolean", |c| {
			Ok(Return::Bool(
				install_file(c, c.text(0).unwrap_or_default()).is_some_and(|p| p.is_file()),
			))
		})
		.static_fn("checkSaveFolderExists", &[TEXT], "boolean", |c| {
			let cache = c.state.cache_dir.borrow().clone();
			let name = c.text(0).unwrap_or_default();
			let found = cache.is_some_and(|cache| save_folders::save_folder_exists(&cache, name));
			Ok(Return::Bool(found))
		})
		// the file is one of the folder of the world the screens named (`setWorld`, the game mode)
		.static_fn("checkSaveFileExists", &[TEXT], "boolean", |c| {
			let name = c.text(0).unwrap_or_default();
			let found = current_world_folder(c.state).is_some_and(|folder| folder.join(name).exists());
			Ok(Return::Bool(found))
		})
		// a living character is saved in the world's player database
		.static_fn("checkSavePlayerExists", &[], "boolean", |c| {
			Ok(Return::Bool(current_world_folder(c.state).is_some_and(|folder| has_living_player(&folder))))
		})
		.static_fn("sanitizeWorldName", &[TEXT], "String", |c| {
			Ok(Return::Text(sanitize_world_name(c.text(0).unwrap_or_default())))
		})
		.static_fn("reloadLuaFile", &[TEXT], "void", reload_lua_file);
	class.build().statics
}

/// The folder of the world the screens named: `Saves/<game mode>/<world name>` of the cache folder.
fn current_world_folder(state: &ClientState) -> Option<std::path::PathBuf> {
	let cache = state.cache_dir.borrow().clone()?;
	let setup = state.setup.borrow();
	save_folders::world_folder(&cache, setup.game_mode_text(), setup.world_name.as_deref()?)
}

/// Whether the folder's `players.db` holds the local player (row 1) alive.
pub fn has_living_player(folder: &std::path::Path) -> bool {
	pz_save::database::read_local_players(&folder.join("players.db"))
		.is_ok_and(|rows| rows.iter().any(|row| row.id == pz_save::database::LOCAL_PLAYER_ID && !row.is_dead))
}

// pzr:dev D250 `fileExists` looks in the installed game only: a mod cannot shadow a file
/// A path below the install, or none when it climbs out of it or the client has no install.
fn install_file(
	c: &Cx<'_, '_, ClientState>,
	relative: &str,
) -> Option<std::path::PathBuf> {
	if relative.contains(PARENT_PATH) {
		return None;
	}
	Some(c.state.install.borrow().as_ref()?.join(relative))
}

/// Spaces become underscores, the characters a file name may not hold are deleted, and the result is trimmed (N13).
pub fn sanitize_world_name(text: &str) -> String {
	let kept: String = text
		.chars()
		.filter(|character| !REMOVED_NAME_CHARACTERS.contains(character))
		.map(|character| {
			if character == ' ' {
				SPACE_REPLACEMENT
			} else {
				character
			}
		})
		.collect();
	kept.trim().to_owned()
}

/// Runs a game file again in the VM: its functions are defined anew. A file that cannot be read or raises an error is logged and nothing else happens.
fn reload_lua_file(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let name = c.text(0).unwrap_or_default().to_owned();
	let Some(bytes) = install_file(c, &name).and_then(|path| std::fs::read(path).ok()) else {
		c.state.log_line(format!("reloadLuaFile: cannot read {name}"));
		return nothing();
	};
	let chunk_name = format!("@{name}");
	if let Err(error) = c.lua().load_file_bytes(&bytes, &chunk_name).and_then(|run| run.call(&[])) {
		c.state.log_line(format!("ERROR: Lua {name}> {}", error.message()));
	}
	nothing()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_world_name_loses_its_special_characters_and_its_spaces() {
		assert_eq!(sanitize_world_name("my: world/1"), "my_world1");
	}
}
