//! Basements and the access stamps above them: where they go for a seed, the buildings they make, and stamping them into
//! chunks (`docs/design/world.md` section 3.4 step 3 and per-chunk step 2; spec `spec/data/map-extras.md` B4 to B9).
//!
//! Placement is the only part of world generation that depends on the seed (design section 6): the same seed text gives the
//! same placements. [`BasementPlan`] holds what placement reads (the definitions, the locations, the stamps) so that a seed
//! can be tried cheaply; [`PlacedBasements`] is the result a world keeps and applies to every chunk it makes.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::{Path, PathBuf};

use pz_data_maps::basements::{
	DefinitionSet, Placement, SpawnLocation, Stamp, read_definitions, read_saved_basements,
	read_stamp, spawn_locations,
};
use pz_data_maps::grid::{CellPos, ChunkPos};
use pz_data_maps::zones::read_zone_file;
use pz_data_maps::{MapFolder, MetaGrid, maps_root, open_map_folders};

use super::builder::{WorldBuildError, build_error};
use crate::basements::{
	Catalog, PlacedBuildings, StampTiles, place_buildings, place_world, stamp_chunk,
};
use crate::objects::{CreatedChunk, TileSprites};

/// The folder of the install that holds the basement stamps, and the one that holds the access stamps (B1).
const BASEMENT_STAMPS: &str = "media/binmap";
const ACCESS_STAMPS: &str = "media/basement_access";
const STAMP_SUFFIX: &str = ".pzby";
/// The files of a map folder that register definitions and spawn locations (B4, B5).
const DEFINITIONS_FILE: &str = "basements.lua";
const ZONES_FILE: &str = "objects.lua";

/// Where a world gets its basement placements from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum BasementSource {
	/// Drawn from the seed text, exactly as the original draws them (B6). The default.
	#[default]
	FromSeed,
	/// Read from a save's `map_basements.bin`; nothing is drawn (B9).
	SavedFile(PathBuf),
	/// No basement and no access stamp: the world is the map files alone (the world before placement existed).
	Off,
}

/// What basement placement reads: the usable definitions, the places a basement may go and the stamps. Built once from the
/// install; [`BasementPlan::place`] then gives the placements of any seed text without reading anything again.
#[derive(Debug, Clone, Default)]
pub struct BasementPlan {
	catalog: Catalog,
	locations: Vec<SpawnLocation>,
	map_cells: HashSet<CellPos>,
	stamps: BTreeMap<String, Stamp>,
	problems: Vec<String>,
}

impl BasementPlan {
	/// Opens the map folders of a `Map` setting and reads the plan of the first that registers basement definitions.
	pub fn load(
		install: &Path,
		map_setting: &str,
	) -> Result<BasementPlan, WorldBuildError> {
		let found = open_map_folders(map_setting, &[maps_root(install)]).map_err(build_error)?;
		BasementPlan::from_folders(install, &found.folders)
	}

	/// The plan of the first folder (in priority order) that has a `basements.lua`. Several map ids would be placed in the
	/// iteration order of a hash map keyed by the id text (B6b, source only), which is not specified, so only one is used and
	/// the others are reported.
	pub(crate) fn from_folders(
		install: &Path,
		folders: &[MapFolder],
	) -> Result<BasementPlan, WorldBuildError> {
		let folder_path = |folder: &MapFolder| maps_root(install).join(&folder.name);
		let mut with_definitions =
			folders.iter().filter(|folder| folder_path(folder).join(DEFINITIONS_FILE).is_file());
		let Some(chosen) = with_definitions.next() else {
			return Ok(BasementPlan::default());
		};
		let mut plan = BasementPlan {
			map_cells: chosen.cells.iter().copied().collect(),
			..BasementPlan::default()
		};
		for ignored in with_definitions {
			plan.problems.push(format!(
				"basements: only the map folder {} places basements; {} registers definitions too (several map ids are not specified)",
				chosen.name, ignored.name
			));
		}
		plan.read_folder(install, &folder_path(chosen), &chosen.name)?;
		Ok(plan)
	}

	fn read_folder(
		&mut self,
		install: &Path,
		folder: &Path,
		map_id: &str,
	) -> Result<(), WorldBuildError> {
		let registrations = read_definitions(&read_text(&folder.join(DEFINITIONS_FILE))?)
			.map_err(|error| build_error(format!("{DEFINITIONS_FILE}: {error}")))?;
		self.problems.extend(registrations.problems);
		let set =
			registrations.sets.into_iter().find(|set| set.map_id == map_id).unwrap_or_default();
		let stamps = StampFiles {
			install,
		};
		self.stamps = stamps.read_all(&set);
		let known = |name: &str| self.stamps.get(name).cloned();
		self.catalog = Catalog::build(&set, &known, &known);
		let zones = read_text(&folder.join(ZONES_FILE)).unwrap_or_default();
		self.locations = spawn_locations(&read_zone_file(&zones, "objects").zones);
		self.locations.extend(set.spawn_locations);
		Ok(())
	}

	/// B6: the placements of a world made from a seed text, in placement order.
	pub fn place(
		&self,
		seed_text: &str,
	) -> Vec<Placement> {
		let in_map = |cell: CellPos| self.map_cells.contains(&cell);
		place_world(seed_text, &self.locations, &self.catalog, &in_map)
	}

	/// How many places a basement may go.
	pub fn location_count(&self) -> usize {
		self.locations.len()
	}

	/// Why the plan is incomplete, if it is.
	pub fn problems(&self) -> &[String] {
		&self.problems
	}
}

/// The stamp files of an install.
struct StampFiles<'a> {
	install: &'a Path,
}

impl StampFiles<'_> {
	fn read(
		&self,
		folder: &str,
		name: &str,
	) -> Option<Stamp> {
		let path = self.install.join(folder).join(format!("{name}{STAMP_SUFFIX}"));
		read_stamp(&std::fs::read(path).ok()?).ok()
	}

	/// A stamp by file stem: a basement stamp first, then an access stamp (the stock names never collide).
	fn named(
		&self,
		name: &str,
	) -> Option<Stamp> {
		self.read(BASEMENT_STAMPS, name).or_else(|| self.read(ACCESS_STAMPS, name))
	}

	/// Every stamp a set of definitions names that can be read.
	fn read_all(
		&self,
		set: &DefinitionSet,
	) -> BTreeMap<String, Stamp> {
		let basements = set.basements.iter().map(|d| (BASEMENT_STAMPS, &d.name));
		let access = set.access.iter().map(|d| (ACCESS_STAMPS, &d.name));
		basements
			.chain(access)
			.filter_map(|(folder, name)| Some((name.clone(), self.read(folder, name)?)))
			.collect()
	}
}

fn read_text(path: &Path) -> Result<String, WorldBuildError> {
	std::fs::read(path)
		.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
		.map_err(|error| build_error(format!("{}: {error}", path.display())))
}

/// The placements of a world, the buildings they made, and the stamps ready to be written into chunks.
#[derive(Debug, Default)]
pub struct PlacedBasements {
	placements: Vec<Placement>,
	buildings: PlacedBuildings,
	tiles: BTreeMap<String, StampTiles<'static>>,
}

impl PlacedBasements {
	/// No basement at all.
	pub fn none() -> PlacedBasements {
		PlacedBasements::default()
	}

	/// Places the basements of a recipe's source. `plan` is the plan of the install (needed only for a draw). The buildings are
	/// added to or merged into `grid` (B7). Problems met on the way go to `problems`.
	pub(crate) fn make(
		source: &BasementSource,
		seed_text: &str,
		install: &Path,
		plan: Option<BasementPlan>,
		grid: &mut MetaGrid,
		problems: &mut Vec<String>,
	) -> Result<PlacedBasements, WorldBuildError> {
		let (placements, mut stamps) = match (source, plan) {
			(BasementSource::Off, _) | (BasementSource::FromSeed, None) => {
				return Ok(PlacedBasements::none());
			}
			(BasementSource::FromSeed, Some(plan)) => {
				problems.extend(plan.problems.iter().cloned());
				(plan.place(seed_text), plan.stamps)
			}
			(BasementSource::SavedFile(path), _) => {
				let bytes = std::fs::read(path)
					.map_err(|error| build_error(format!("{}: {error}", path.display())))?;
				let saved = read_saved_basements(&bytes)
					.map_err(|error| build_error(format!("{}: {error}", path.display())))?;
				(saved.placements, BTreeMap::new())
			}
		};
		let used = stamp_names(&placements);
		stamps.retain(|name, _| used.contains(name.as_str()));
		for name in &used {
			if !stamps.contains_key(*name) {
				match (StampFiles {
					install,
				})
				.named(name)
				{
					Some(stamp) => {
						stamps.insert((*name).to_owned(), stamp);
					}
					None => problems.push(format!("basements: no stamp file for {name}")),
				}
			}
		}
		let buildings = place_buildings(grid, &placements, &|p| stamps.get(&p.name));
		let tiles =
			stamps.into_iter().map(|(name, stamp)| (name, StampTiles::owned(stamp))).collect();
		Ok(PlacedBasements {
			placements,
			buildings,
			tiles,
		})
	}

	/// The stamps in placement order: where each goes, at which lowest level, and its name (B6, B9).
	pub fn placements(&self) -> &[Placement] {
		&self.placements
	}

	/// What making the buildings did: buildings created, added, merged (B7).
	pub fn buildings(&self) -> &PlacedBuildings {
		&self.buildings
	}

	/// B8: writes the part of every placed stamp that lies in the chunk, in placement order, into a chunk made from the map
	/// files and before erosion dresses it.
	pub(crate) fn stamp_into(
		&self,
		created: &mut CreatedChunk,
		sprites: &mut TileSprites,
		pos: ChunkPos,
	) {
		if self.placements.is_empty() {
			return;
		}
		stamp_chunk(created, sprites, pos, &self.placements, &|p| self.tiles.get(&p.name));
	}
}

fn stamp_names(placements: &[Placement]) -> BTreeSet<&str> {
	placements.iter().map(|p| p.name.as_str()).collect()
}
