//! What the load screen shows of a saved game: `getSaveInfo("<game mode>/<world>")` (spec/sim/live-start.md LS29; fields measured on the stock client over a stock
//! solo folder): the game mode, when it was last played, the maps, whether the character is alive, the players of the folder and the save version.

use std::path::Path;
use std::time::SystemTime;

use pz_lua::{Exception, Return, Value};
use pz_log::clock::{Clock, SystemClock};
use pz_save::database::read_local_players;
use pz_save::world::MapVersionFile;

use super::ClientState;
use super::save_folders::world_folder;
use super::state_class::Cx;

const MAP_VERSION_FILE: &str = "map_ver.bin";
const PLAYERS_FILE: &str = "players.db";
/// The version number a folder without a readable `map_ver.bin` has: none.
const NO_VERSION: f64 = 0.0;
/// The first four bytes of `map_ver.bin`: the save version.
const VERSION_BYTES: usize = 4;

/// The table of a saved game's facts; nil for a name that is not a folder.
pub fn save_info(
	c: &Cx<'_, '_, ClientState>,
	cache: &Path,
	relative: &str,
) -> Result<Return, Exception> {
	// a bare world name is a world of the game mode the screens set (the Continue button asks for the latest world by its name)
	let current_mode = c.state.setup.borrow().game_mode_text().to_owned();
	let (mode, world) = relative.split_once('/').unwrap_or((current_mode.as_str(), relative));
	let relative = format!("{mode}/{world}");
	let Some(folder) = world_folder(cache, mode, world).filter(|folder| folder.is_dir()) else {
		return Ok(Return::Null);
	};
	let fail = |why: pz_lua::LuaError| Exception(why.to_string());
	let lua = c.lua();
	let table = lua.create_table();
	let set = |key: &str, value: Value| table.set_str(key, &value).map_err(fail);
	let map_file = std::fs::read(folder.join(MAP_VERSION_FILE)).unwrap_or_default();
	let maps = MapVersionFile::decode(&map_file).map(|file| file.maps).unwrap_or_default();
	let rows = read_local_players(&folder.join(PLAYERS_FILE)).unwrap_or_default();
	let players = lua.create_table();
	for (at, row) in rows.iter().enumerate() {
		let player = lua.create_table();
		player.set_str("isDead", &Value::Bool(row.is_dead)).map_err(fail)?;
		player.set_str("name", &Value::text(&row.name)).map_err(fail)?;
		player.set_str("sqlID", &Value::Number(row.id as f64)).map_err(fail)?;
		players.set(&Value::Number((at + 1) as f64), &Value::Table(player)).map_err(fail)?;
	}
	set("gameMode", Value::text(mode))?;
	set("saveName", Value::text(world))?;
	set("saveDir", Value::text(&relative))?;
	set("mapName", Value::text(&maps))?;
	set("lastPlayed", Value::text(&last_played(&folder)))?;
	set("playerAlive", Value::Bool(rows.iter().any(|row| !row.is_dead)))?;
	set("players", Value::Table(players))?;
	set("worldVersion", Value::Number(version_of(&map_file)))?;
	if let Ok(mods) = lua.eval("return ActiveMods.getById('currentGame')", "=save-info").map(|values| values.into_iter().next()) {
		set("activeMods", mods.unwrap_or(Value::Nil))?;
	}
	Ok(Return::Value(Value::Table(table)))
}

/// The save version at the front of `map_ver.bin`.
fn version_of(bytes: &[u8]) -> f64 {
	bytes.get(..VERSION_BYTES).map_or(NO_VERSION, |head| f64::from(i32::from_be_bytes([head[0], head[1], head[2], head[3]])))
}

// pzr:dev D677 the time is the modification time of the world's folder (the stock's rule is not measured), and a bare world name is a world of the current game mode
/// When the folder was last written, as the load screen shows it: `dd/MM/yyyy HH:mm` in local time.
fn last_played(folder: &Path) -> String {
	let moment = std::fs::metadata(folder).and_then(|meta| meta.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
	let stamp = SystemClock.local_of(moment);
	format!("{:02}/{:02}/{:04} {:02}:{:02}", stamp.day, stamp.month, stamp.year, stamp.hour, stamp.minute)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_version_is_the_first_number_of_the_map_file() {
		assert_eq!(version_of(&[0, 0, 0, 251, 9, 9]), 251.0);
		assert_eq!(version_of(&[]), NO_VERSION);
	}
}
