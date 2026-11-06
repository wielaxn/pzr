//! The five companion files beside the tile definitions (spec `spec/data/tile-definitions.md` C1 to C9, ledger
//! `data.tiles.companion.001`): `seating.txt`, `seams.txt`, `tileGeometry.txt`, `spriteModels.txt` and
//! `tileDepthTextureAssignments.txt`. Each is read into data sets, one per source (the stock folder, named `game`,
//! and each enabled mod that has the file in its `common` media folder), and a manager keeps the sets in the
//! order its lookups use. Only seating is read by the dedicated server; the other four are for the client.
//!
//! None of them changes a sprite's properties or flags. Every reader takes text and never panics; a file that
//! cannot be read gives an empty set (or what was read before the error) and a problem for the log.

mod depth;
mod geometry;
mod grammar;
mod seams;
mod seating;
mod sprite_models;
mod tileset;

use std::path::{Path, PathBuf};

pub use depth::{DepthManager, DepthSet, read_depth_assignments};
pub use geometry::{GeometryManager, GeometrySet, GeometryTile, Plane, Shape, read_geometry};
pub use grammar::{AddressForm, CompanionBlock, NumberForm, read_companion_text};
pub use seams::{SeamEdge, SeamManager, SeamSet, SeamTile, read_seams, split_sprite_name};
pub use seating::{SeatPosition, SeatTile, SeatingManager, SeatingSet, read_seating};
pub use sprite_models::{SpriteModel, SpriteModelManager, SpriteModelSet, read_sprite_models};
pub use tileset::{FileRead, TileDataSet, TileEntry, Tileset};

/// C1: the media folder of the install that holds the five files, and their names.
pub const STOCK_MEDIA_FOLDER: &str = "media";
pub const SEATING_FILE: &str = "seating.txt";
pub const SEAMS_FILE: &str = "seams.txt";
pub const GEOMETRY_FILE: &str = "tileGeometry.txt";
pub const SPRITE_MODELS_FILE: &str = "spriteModels.txt";
pub const DEPTH_FILE: &str = "tileDepthTextureAssignments.txt";
/// C1: the name of the stock data set.
pub const STOCK_SOURCE: &str = "game";

/// An enabled mod's `common` media folder (C8: a mod's file is read from there only).
#[derive(Debug, Clone)]
pub struct ModMedia {
	pub id: String,
	pub media_folder: PathBuf,
}

/// The five managers of an install and its enabled mods.
#[derive(Debug, Clone, Default)]
pub struct CompanionFiles {
	pub seating: SeatingManager,
	pub seams: SeamManager,
	pub geometry: GeometryManager,
	pub sprite_models: SpriteModelManager,
	pub depth: DepthManager,
	/// What the readers logged.
	pub problems: Vec<String>,
}

impl CompanionFiles {
	/// C1, C8: reads the stock files of `install` and each mod's files (mods in their enabled order). A missing file
	/// is an empty set without a message. Seating, seams and depth assignments list the mods first and the stock
	/// set last; geometry and sprite models list the stock set first.
	pub fn load(install: &Path, mods: &[ModMedia]) -> CompanionFiles {
		let mut files = CompanionFiles::default();
		let sources = || {
			std::iter::once((STOCK_SOURCE, install.join(STOCK_MEDIA_FOLDER)))
				.chain(mods.iter().map(|m| (m.id.as_str(), m.media_folder.clone())))
		};
		let mut seating = Vec::new();
		let mut seams = Vec::new();
		let mut depth = Vec::new();
		for (source, folder) in sources() {
			if let Some(text) = read_text(&folder.join(SEATING_FILE)) {
				seating.push(files.keep(read_seating(source, &text)));
			}
			if let Some(text) = read_text(&folder.join(SEAMS_FILE)) {
				seams.push(files.keep(read_seams(source, &text)));
			}
			if let Some(text) = read_text(&folder.join(GEOMETRY_FILE)) {
				let set = files.keep(read_geometry(source, &text));
				files.geometry.sets.push(set);
			}
			if let Some(text) = read_text(&folder.join(SPRITE_MODELS_FILE)) {
				let set = files.keep(read_sprite_models(source, &text));
				files.sprite_models.sets.push(set);
			}
			if let Some(text) = read_text(&folder.join(DEPTH_FILE)) {
				let (set, problems) = read_depth_assignments(source, &text);
				files.problems.extend(problems);
				depth.push(set);
			}
		}
		files.seating.sets = mods_first(seating);
		files.seams.sets = mods_first(seams);
		files.depth.sets = mods_first(depth);
		files
	}

	fn keep<T>(&mut self, (set, problems): FileRead<T>) -> TileDataSet<T> {
		self.problems.extend(problems);
		set
	}
}

/// The sets as read (stock first) in list order mods first, stock last: the mods in their order, then `game`.
fn mods_first<T>(mut sets: Vec<T>) -> Vec<T> {
	if !sets.is_empty() {
		let stock = sets.remove(0);
		sets.push(stock);
	}
	sets
}

fn read_text(path: &Path) -> Option<String> {
	std::fs::read(path)
		.ok()
		.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
	use super::*;

	fn write(dir: &Path, name: &str, text: &str) {
		std::fs::create_dir_all(dir).unwrap();
		std::fs::write(dir.join(name), text).unwrap();
	}

	#[test]
	fn managers_list_mods_first_for_seating_and_stock_first_for_geometry() {
		let root = std::env::temp_dir().join(format!("pz-companion-{}", std::process::id()));
		let (install, mod_media) = (root.join("install"), root.join("mod").join("media"));
		let seat = |id: &str| {
			format!(
				"seating {{ VERSION = 3, tileset {{ name = t, tile {{ xy = 0 0, position {{ id = {id}, }} }} }} }}"
			)
		};
		write(&install.join("media"), SEATING_FILE, &seat("S"));
		write(&mod_media, SEATING_FILE, &seat("N"));
		let geometry = |s: &str| {
			format!(
				"g {{ VERSION = 2, tileset {{ name = t, tile {{ xy = 0x0, properties {{ Surface = {s}, }} }} }} }}"
			)
		};
		write(&install.join("media"), GEOMETRY_FILE, &geometry("1"));
		write(&mod_media, GEOMETRY_FILE, &geometry("2"));
		let mods = [ModMedia {
			id: "mod".into(),
			media_folder: mod_media,
		}];
		let files = CompanionFiles::load(&install, &mods);
		assert_eq!(
			files.seating.tile("t", 0, 0).unwrap().positions[0].id,
			"N",
			"the mod beats the stock file"
		);
		assert_eq!(
			files.geometry.tile_property("t", 0, 0, "Surface"),
			Some("2"),
			"the later set overrides"
		);
		assert_eq!(files.seating.sets.last().unwrap().source, STOCK_SOURCE);
		assert_eq!(files.geometry.sets[0].source, STOCK_SOURCE);
		assert!(
			files.seams.sets.is_empty() && files.depth.sets.is_empty(),
			"missing files give no set"
		);
		assert!(files.problems.is_empty());
		let _ = std::fs::remove_dir_all(root);
	}
}
