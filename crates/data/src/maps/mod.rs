//! Map folders and their cell files (spec `spec/data/map-files.md`): the `Map` setting and `map.info`, cell
//! headers, cell squares, rooms and buildings combined over folders into the meta grid, chunk zombie intensity,
//! collision summaries, and the objects a newly created chunk gets from its tile names.
//!
//! - [`open_map_folders`] finds the folders a `Map` setting loads (D1, D2, D5); [`MetaGrid::load`] reads every
//!   cell header into cells, rooms and buildings (H1 to H7, R1 to R7, W1, W2, W5).
//! - [`chunk_intensity`] gives a chunk's zombie intensity (Z1, Z2).
//! - [`objects::create_chunk`] turns a chunk's squares into objects (P1 to P8, W3, O1 to O17) with the sprite
//!   definitions passed in as [`objects::TileSprites`].
//! - [`read_collision_summary`] reads `chunkdata_X_Y.bin` (K1).
//!
//! The extras of a folder (spec `spec/data/map-extras.md`):
//!
//! - [`zones`]: the zone tables, street zones, the plain zone list and zones at a square (Z1 to Z11, N1, N2);
//!   [`lua_tables`] is the small Lua reader the data files of a folder need.
//! - [`spawn_points`]: spawn point files and spawn regions (S1 to S3); [`spawn_draw`]: the `SpawnPoint` option and the
//!   draw of a new player's square (S4, quirk Q067 behind a switch).
//! - [`basements`]: stamp files, `basements.lua`, locations, the exact placement from the seed text, the saved placement
//!   file, the buildings placed stamps make and their stamping into new chunks (B1 to B9).
//! - [`worldmap`]: the in-game map's vector file (V2).
//!
//! Every reader takes bytes and never panics: a truncated or garbage file is a [`MapFileError`] for that file,
//! and the load carries on as the game does (the error is logged).

pub mod basements;
mod bytes;
pub mod chunkdata;
pub mod folder;
pub mod grid;
pub mod header;
pub mod info;
pub mod intensity;
pub mod intensity_noise;
pub mod lua_tables;
pub mod meta;
pub mod objects;
pub mod rooms;
pub mod spawn_draw;
pub mod spawn_points;
pub mod squares;
pub mod worldmap;
pub mod zones;

#[cfg(test)]
mod tests;

use std::fmt;
use std::path::{Path, PathBuf};

pub use chunkdata::{ChunkCollision, CollisionSummary, read_collision_summary};
pub use folder::{MAP_INFO_FILE, MapFolder};
pub use header::{CellHeader, MetaObject, RoomRecord, SquareRect, read_cell_header};
pub use info::{MapInfo, lot_directories, read_map_info};
pub use intensity::chunk_intensity;
pub use intensity_noise::{ClosestRule, IntensityNoise, NoiseLayer, STOCK_LAYERS};
pub use meta::{MetaCell, MetaGrid};
pub use rooms::{Bounds, Building, Room, cell_based_id};
pub use squares::{ChunkSquares, ChunkTable, SquareEntry, read_chunk_squares, read_chunk_table};

use crate::DataError;

/// The folder below an install or a mod's version folder that holds map folders (D5).
pub const MAPS_FOLDER: &str = "media/maps";
/// The server's default `Map` setting (map-files Inputs).
pub const DEFAULT_MAP_SETTING: &str = "Muldraugh, KY";

/// A problem reading one map file (the game logs it and carries on).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapFileError {
	pub message: String,
}

impl MapFileError {
	pub fn new(message: impl Into<String>) -> MapFileError {
		MapFileError {
			message: message.into(),
		}
	}

	/// The same problem, naming the file.
	pub fn in_file(self, file: &str) -> MapFileError {
		MapFileError::new(format!("{file}: {}", self.message))
	}
}

impl fmt::Display for MapFileError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(&self.message)
	}
}

impl std::error::Error for MapFileError {}

/// The folders a `Map` setting loads, in priority order, and their names as listed (Lua `getLotDirectories()`).
#[derive(Debug, Clone)]
pub struct MapFolders {
	pub lot_directories: Vec<String>,
	pub folders: Vec<MapFolder>,
}

/// D1, D2, D5: the folders a `Map` setting names, looked up by name in the given `media/maps` folders (the first
/// that has the folder wins; the caller orders them). A listed folder that exists nowhere is kept as an empty
/// folder, so its priority position is used up (D2).
pub fn open_map_folders(setting: &str, roots: &[PathBuf]) -> Result<MapFolders, DataError> {
	let find = |name: &str| -> Option<PathBuf> {
		roots
			.iter()
			.map(|root| root.join(name))
			.find(|path| path.is_dir())
	};
	let info_of = |name: &str| {
		let path = find(name)?.join(MAP_INFO_FILE);
		let bytes = std::fs::read(path).ok()?;
		Some(read_map_info(&String::from_utf8_lossy(&bytes)))
	};
	let lot_directories = lot_directories(setting, info_of);
	let mut folders = Vec::with_capacity(lot_directories.len());
	for name in &lot_directories {
		folders.push(match find(name) {
			Some(path) => MapFolder::open(name, &path)?,
			None => MapFolder::missing(name),
		});
	}
	Ok(MapFolders {
		lot_directories,
		folders,
	})
}

/// The `media/maps` folder of an install or mod version folder.
pub fn maps_root(folder: &Path) -> PathBuf {
	folder.join(MAPS_FOLDER)
}
