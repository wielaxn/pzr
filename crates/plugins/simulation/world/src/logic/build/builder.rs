//! Building a world for a seed from an install (`docs/design/world.md` section 3.4, "World-wide").
//!
//! Steps: the map folders and the meta grid, the tile definitions, basement placement with the buildings it makes (B6, B7),
//! and erosion's start. Over a save (step W11) the placements come from the save's file and its chunk files replace making
//! the chunks it holds.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::objects::TileSprites;
use pz_core::WorldSeed;
use pz_data::script::script_sources;
use pz_data_maps::{DEFAULT_MAP_SETTING, MetaGrid, maps_root, open_map_folders};
use pz_data_tiles::{SpriteTable, load_sprite_table, read_entity_sprites, stock_tile_files};

use super::basements::{BasementPlan, BasementSource, PlacedBasements};
use super::create::ChunkSource;
use super::overlay::SaveOverlay;
use crate::erosion::{Erosion, ErosionSetup};
use crate::map::WorldMap;
use crate::rooms::RoomIndex;
use crate::tiles::TileCatalog;
use crate::view::WorldSetup;

/// What a world is made from.
#[derive(Debug, Clone)]
pub struct WorldRecipe {
	/// The game install whose map files, scripts and tile definitions the world reads.
	pub install: PathBuf,
	/// The `Map` setting that chooses the map folders.
	pub map_setting: String,
	pub seed: WorldSeed,
	/// Where basements and their access stamps come from: drawn from the seed (the default), a save's file, or none.
	pub basements: BasementSource,
	pub erosion: ErosionSetup,
	/// A world save to read (design 3.7): its chunk files take the place of making those chunks, and its `map_basements.bin`
	/// the place of drawing the basements when `basements` is `FromSeed`. Read only.
	pub save: Option<PathBuf>,
	/// How many chunks the world keeps when asked to release some; `None` keeps every chunk it made.
	pub max_loaded_chunks: Option<usize>,
	/// The tile definitions when the caller has read them already ([`read_tile_table`]); `None`: the build reads them.
	pub tiles: Option<SpriteTable>,
}

impl WorldRecipe {
	/// The stock map, the golden seed and no limit on chunks, with the given erosion setup.
	pub fn new(
		install: impl Into<PathBuf>,
		erosion: ErosionSetup,
	) -> WorldRecipe {
		WorldRecipe {
			install: install.into(),
			map_setting: DEFAULT_MAP_SETTING.to_owned(),
			seed: WorldSeed::default(),
			basements: BasementSource::default(),
			erosion,
			save: None,
			max_loaded_chunks: None,
			tiles: None,
		}
	}
}

/// Reads the tile definitions of an install into the sprite name table: the stock files and the sprites the entity scripts name.
pub fn read_tile_table(install: &Path) -> Result<SpriteTable, WorldBuildError> {
	let entities = read_entity_sprites(&script_sources(install, &[])).map_err(build_error)?;
	Ok(load_sprite_table(&stock_tile_files(install), &[], &entities))
}

/// Why a world could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldBuildError {
	pub message: String,
}

impl fmt::Display for WorldBuildError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		f.write_str(&self.message)
	}
}

impl std::error::Error for WorldBuildError {}

pub(super) fn build_error(error: impl fmt::Display) -> WorldBuildError {
	WorldBuildError {
		message: error.to_string(),
	}
}

/// Builds worlds.
pub struct WorldBuilder;

impl WorldBuilder {
	/// Reads the map folders, the tile definitions, places the basements and starts erosion. No chunk is made yet.
	pub fn build(recipe: WorldRecipe) -> Result<WorldMap, WorldBuildError> {
		#[cfg(feature = "build-counter")]
		super::build_count::note_build();
		let roots = vec![maps_root(&recipe.install)];
		let found = open_map_folders(&recipe.map_setting, &roots).map_err(build_error)?;
		let mut problems = Vec::new();
		let save = recipe
			.save
			.as_deref()
			.map(|folder| SaveOverlay::open(folder, &recipe.install, &mut problems))
			.transpose()?;
		let basements = basement_source(&recipe.basements, save.as_ref());
		let plan = match &basements {
			BasementSource::FromSeed => {
				Some(BasementPlan::from_folders(&recipe.install, &found.folders)?)
			}
			_ => None,
		};
		let mut grid = MetaGrid::load(found.folders);
		let table = match recipe.tiles {
			Some(table) => table,
			None => read_tile_table(&recipe.install)?,
		};
		problems.extend(grid.problems.iter().cloned());
		problems.extend(table.problems.iter().cloned());
		let placed = PlacedBasements::make(
			&basements,
			recipe.seed.text(),
			&recipe.install,
			plan,
			&mut grid,
			&mut problems,
		)?;
		let erosion = Erosion::start(&recipe.erosion);
		if let Some(warning) = erosion.warning() {
			problems.insert(0, warning);
		}
		let setup = WorldSetup {
			map_setting: recipe.map_setting,
			erosion: recipe.erosion,
		};
		Ok(WorldMap::assemble(
			recipe.seed,
			setup,
			TileCatalog::new(TileSprites::new(table.sprites)),
			RoomIndex::new(grid),
			ChunkSource::new(erosion, placed, save),
			problems,
			recipe.max_loaded_chunks,
		))
	}
}

/// Where the placements come from: the save's file wins over drawing from the seed (design 3.7); a recipe that names a file
/// or no placement keeps its choice.
fn basement_source(
	wanted: &BasementSource,
	save: Option<&SaveOverlay>,
) -> BasementSource {
	let saved = save.and_then(SaveOverlay::basements_file);
	match (wanted, saved) {
		(BasementSource::FromSeed, Some(file)) => BasementSource::SavedFile(file),
		_ => wanted.clone(),
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::path::Path;

	const PLACEMENT_FILE: &str = "map_basements.bin";

	#[test]
	fn a_save_file_beats_drawing_the_basements_unless_the_recipe_chose_a_file_or_none() {
		let folder = std::env::temp_dir().join(format!("pz_overlay_test_{}", std::process::id()));
		std::fs::create_dir_all(&folder).unwrap();
		let without =
			SaveOverlay::open(&folder, Path::new("/nonexistent"), &mut Vec::new()).unwrap();
		assert_eq!(
			basement_source(&BasementSource::FromSeed, Some(&without)),
			BasementSource::FromSeed
		);
		std::fs::write(folder.join(PLACEMENT_FILE), [0u8; 4]).unwrap();
		let with = SaveOverlay::open(&folder, Path::new("/nonexistent"), &mut Vec::new()).unwrap();
		let file = folder.join(PLACEMENT_FILE);
		assert_eq!(
			basement_source(&BasementSource::FromSeed, Some(&with)),
			BasementSource::SavedFile(file)
		);
		assert_eq!(basement_source(&BasementSource::Off, Some(&with)), BasementSource::Off);
		let other = BasementSource::SavedFile(PathBuf::from("elsewhere.bin"));
		assert_eq!(basement_source(&other, Some(&with)), other);
		assert_eq!(basement_source(&BasementSource::FromSeed, None), BasementSource::FromSeed);
		std::fs::remove_dir_all(&folder).unwrap();
	}
}
