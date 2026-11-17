//! The files of a single-player world's folder and how they are written (spec/sim/live-start.md LS27): the world version and map list, the sandbox options, the
//! generation parameters, the clock, the played character and the small files that carry nothing yet. A folder is written whole; the stock's other files (the
//! chunk files, the meta grid, the zone and population files) are not written yet (queue SAVE-CHUNKS and SAVE-OBJECTS) and a reader makes what is missing again.

use std::fs;
use std::path::Path;

use pz_items::environment::ItemEnvironment;
use pz_items::inventory::ItemStore;
use pz_lua_classes::support::options::OptionSet;
use pz_lua_classes::support::sandbox_files;
use pz_save::database::{LocalPlayerRow, write_empty_vehicles_db, write_players_db};
use pz_save::world::{
	ClockRecord, DEFAULT_CELL_OFFSETS, EMPTY_SOLO_FILES, EMPTY_STATISTICS, MapVersionFile,
	WorldGenerationFile,
};

use super::floor;
use super::registry::ItemRegistry;

pub const MAP_VERSION_FILE: &str = "map_ver.bin";
pub const SANDBOX_FILE: &str = "map_sand.bin";
pub const GENERATION_FILE: &str = "map_worldgen.bin";
pub const CLOCK_FILE: &str = "map_t.bin";
pub const PLAYERS_FILE: &str = "players.db";
const VEHICLES_FILE: &str = "vehicles.db";
const STATISTICS_FILE: &str = "statistics.bin";
const DICTIONARY_FILE: &str = "WorldDictionary.bin";
const MODS_FILE: &str = "mods.txt";
/// The mod list file: the version, the active mods one to a line and an empty list of maps (as the stock writes it).
fn mods_text(mods: &[String]) -> String {
	let lines: String = mods.iter().map(|id| format!("    mod = {id},\n")).collect();
	format!("VERSION = 1,\n\nmods\n{{\n{lines}}}\n\nmaps\n{{\n}}\n")
}

/// What the folder is written from.
pub struct WorldFacts<'a> {
	pub maps: &'a str,
	pub seed: &'a str,
	/// The name of the preset the sandbox options came from.
	pub preset: &'a str,
	pub sandbox: &'a OptionSet,
	pub clock: ClockRecord,
	/// The ids of the mods active in the game: the stock loads the save with exactly these.
	pub mods: &'a [String],
	pub player: Option<LocalPlayerRow>,
}

/// What went wrong writing the folder.
#[derive(Debug)]
pub struct WriteError(pub String);

fn failed<T: std::fmt::Debug>(what: &str) -> impl Fn(T) -> WriteError + '_ {
	move |why| WriteError(format!("{what}: {why:?}"))
}

// pzr:dev D673 the folder holds a subset of the stock's files: no chunk files, meta grid, zones, population, erosion, global data or thumbnail
/// Writes the whole folder: every file is made again from the facts.
pub fn write_world(
	folder: &Path,
	facts: &WorldFacts<'_>,
	scripts: &ItemEnvironment,
	items: &ItemStore,
) -> Result<(), WriteError> {
	fs::create_dir_all(folder).map_err(failed("the world folder"))?;
	let registry = ItemRegistry::from_scripts(scripts);
	let write = |name: &str, bytes: Vec<u8>| fs::write(folder.join(name), bytes).map_err(failed(name));
	write(
		MAP_VERSION_FILE,
		MapVersionFile {
			maps: facts.maps.to_owned(),
		}
		.encode()
		.map_err(failed(MAP_VERSION_FILE))?,
	)?;
	write(SANDBOX_FILE, sandbox_files::save_bytes(facts.sandbox, facts.preset))?;
	write(
		GENERATION_FILE,
		WorldGenerationFile {
			seed: facts.seed.to_owned(),
			cell_offsets: DEFAULT_CELL_OFFSETS,
		}
		.encode()
		.map_err(failed(GENERATION_FILE))?,
	)?;
	write(CLOCK_FILE, facts.clock.encode().map_err(failed(CLOCK_FILE))?)?;
	write(STATISTICS_FILE, EMPTY_STATISTICS.to_vec())?;
	for (name, bytes) in EMPTY_SOLO_FILES {
		write(name, bytes.to_vec())?;
	}
	write(MODS_FILE, mods_text(facts.mods).into_bytes())?;
	write(DICTIONARY_FILE, registry.dictionary().encode().map_err(failed(DICTIONARY_FILE))?)?;
	write(floor::FLOOR_ITEMS_FILE, floor::encode(items, &registry).map_err(failed(floor::FLOOR_ITEMS_FILE))?)?;
	write_vehicles(folder)?;
	write_player(folder, facts.player.as_ref())
}

/// The player's row alone, as the autosave writes it: the other files stay.
pub fn write_player(
	folder: &Path,
	row: Option<&LocalPlayerRow>,
) -> Result<(), WriteError> {
	let rows: Vec<LocalPlayerRow> = row.cloned().into_iter().collect();
	write_players_db(&folder.join(PLAYERS_FILE), &rows).map_err(failed(PLAYERS_FILE))
}

fn write_vehicles(folder: &Path) -> Result<(), WriteError> {
	write_empty_vehicles_db(&folder.join(VEHICLES_FILE)).map_err(failed(VEHICLES_FILE))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_mod_list_is_the_stocks_text() {
		assert_eq!(mods_text(&[]), "VERSION = 1,\n\nmods\n{\n}\n\nmaps\n{\n}\n");
		assert_eq!(
			mods_text(&["pzr_ui".to_owned()]),
			"VERSION = 1,\n\nmods\n{\n    mod = pzr_ui,\n}\n\nmaps\n{\n}\n"
		);
	}
}
