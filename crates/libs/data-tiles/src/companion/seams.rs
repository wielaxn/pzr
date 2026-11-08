//! `seams.txt` (spec tile-definitions.md C4): which roof sprites join the edge of a roof tile.

use super::grammar::{
	AddressForm, CompanionBlock, read_address, read_companion_text, read_version,
};
use super::tileset::{FileRead, TileDataSet, read_tilesets};

/// C2: the only version read.
const ONLY_VERSION: i32 = 1;
/// C1: the sheet has 8 columns (the sprite name is `<tileset>_<column + 8 row>`).
const SHEET_COLUMNS: i32 = 8;
const MASTER_PROPERTY: &str = "master";

/// The sprites that join a roof tile's east and south edges on its level and on the level below, in order, and
/// the tile's text properties.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SeamTile {
	pub east: Vec<String>,
	pub south: Vec<String>,
	pub below_east: Vec<String>,
	pub below_south: Vec<String>,
	pub properties: Vec<(String, String)>,
}

impl SeamTile {
	fn has_content(&self) -> bool {
		!(self.east.is_empty()
			&& self.south.is_empty()
			&& self.below_east.is_empty()
			&& self.below_south.is_empty()
			&& self.properties.is_empty())
	}

	pub fn property(&self, key: &str) -> Option<&str> {
		self.properties
			.iter()
			.rev()
			.find(|(k, _)| k == key)
			.map(|(_, v)| v.as_str())
	}
}

pub type SeamSet = TileDataSet<SeamTile>;

/// C4: reads one seams file. A tile with no list and no property is dropped.
pub fn read_seams(source: &str, text: &str) -> FileRead<SeamTile> {
	let Some(top) = read_companion_text(text) else {
		return (TileDataSet::empty(source), Vec::new());
	};
	if read_version(&top) != Some(ONLY_VERSION) {
		let problem = "seams: the version is missing or not 1, nothing is read".to_owned();
		return (TileDataSet::empty(source), vec![problem]);
	}
	read_tilesets(source, &top, |_, tile| {
		let text = tile.value("xy").ok_or("a tile has no xy")?;
		let address = read_address(text, AddressForm::JoinedByX)
			.ok_or_else(|| format!("bad tile address {text:?}"))?;
		let seam = seam_tile(tile);
		Ok(seam.has_content().then_some((address, seam)))
	})
}

fn seam_tile(tile: &CompanionBlock) -> SeamTile {
	let mut seam = SeamTile::default();
	for block in &tile.children {
		let names = || block.pairs().into_iter().map(|(name, _)| name).collect();
		match block.kind.as_str() {
			"east" => seam.east = names(),
			"south" => seam.south = names(),
			"belowEast" => seam.below_east = names(),
			"belowSouth" => seam.below_south = names(),
			"properties" => seam.properties = block.pairs(),
			_ => {}
		}
	}
	seam
}

/// The seams data sets in list order: the enabled mods in their order, then the stock set `game` last.
#[derive(Debug, Clone, Default)]
pub struct SeamManager {
	pub sets: Vec<SeamSet>,
}

/// Which edge list of a tile is asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeamEdge {
	East,
	South,
	BelowEast,
	BelowSouth,
}

impl SeamManager {
	/// C4: the tile of the first data set that has it.
	pub fn tile(&self, tileset: &str, column: i32, row: i32) -> Option<&SeamTile> {
		self.sets
			.iter()
			.find_map(|set| set.tile(tileset, column, row))
	}

	/// C4: the sprites joining one edge of a sprite's tile. With `follow_master` a tile with a `master` property
	/// uses the lists of the master sprite.
	pub fn joins(
		&self,
		(tileset, column, row): (&str, i32, i32),
		edge: SeamEdge,
		follow_master: bool,
	) -> Option<&[String]> {
		let tile = self.tile(tileset, column, row)?;
		let tile = match tile.property(MASTER_PROPERTY).filter(|_| follow_master) {
			Some(master) => {
				let (name, c, r) = split_sprite_name(master)?;
				self.tile(name, c, r)?
			}
			None => tile,
		};
		let list = match edge {
			SeamEdge::East => &tile.east,
			SeamEdge::South => &tile.south,
			SeamEdge::BelowEast => &tile.below_east,
			SeamEdge::BelowSouth => &tile.below_south,
		};
		(!list.is_empty()).then_some(list.as_slice())
	}
}

/// A sprite name `<tileset>_<index>` as tileset, column and row on the 8-column sheet.
pub fn split_sprite_name(sprite: &str) -> Option<(&str, i32, i32)> {
	let (tileset, index) = sprite.rsplit_once('_')?;
	let index: i32 = index.parse().ok().filter(|i| *i >= 0)?;
	Some((tileset, index % SHEET_COLUMNS, index / SHEET_COLUMNS))
}

#[cfg(test)]
mod tests {
	use super::*;

	const TEXT: &str = "seams { VERSION = 1, tileset { name = roofs_01,
        tile { xy = 0x0, east { roofs_01_0 =, roofs_01_8 =, } belowSouth { roofs_01_6 =, } south { } }
        tile { xy = 1x0, properties { master = roofs_01_0, } }
        tile { xy = 2x0, }
        tile { xy = 3x0, south { roofs_01_1 =, } }
        tile { xy = 0x1, properties { master = roofs_01_3, } } } }";

	fn manager() -> SeamManager {
		SeamManager {
			sets: vec![read_seams("game", TEXT).0],
		}
	}

	#[test]
	fn a_tile_keeps_its_lists_in_order_and_an_empty_tile_is_dropped() {
		let (set, problems) = read_seams("game", TEXT);
		assert!(problems.is_empty());
		assert_eq!(set.tile_count(), 4, "tile 2x0 has nothing");
		let tile = set.tile("roofs_01", 0, 0).unwrap();
		assert_eq!(tile.east, ["roofs_01_0", "roofs_01_8"]);
		assert_eq!(tile.below_south, ["roofs_01_6"]);
		assert!(tile.south.is_empty(), "an empty block is no list");
	}

	#[test]
	fn a_master_tile_borrows_its_masters_lists_only_when_asked() {
		let manager = manager();
		let own = ("roofs_01", 1, 0);
		assert_eq!(manager.joins(own, SeamEdge::East, false), None);
		assert_eq!(
			manager
				.joins(own, SeamEdge::East, true)
				.map(<[String]>::len),
			Some(2)
		);
		assert_eq!(
			manager.tile("roofs_01", 1, 0).unwrap().property("master"),
			Some("roofs_01_0")
		);
		assert_eq!(manager.joins(own, SeamEdge::South, true), None);
		assert_eq!(
			manager
				.joins(("roofs_01", 0, 1), SeamEdge::South, true)
				.map(<[String]>::len),
			Some(1)
		);
		assert_eq!(
			manager.joins(("roofs_01", 5, 5), SeamEdge::East, true),
			None
		);
	}

	#[test]
	fn the_first_set_that_has_the_tile_answers() {
		let modded = "seams { VERSION = 1, tileset { name = roofs_01, tile { xy = 0x0, east { mod_1 =, } } } }";
		let manager = SeamManager {
			sets: vec![read_seams("mod", modded).0, read_seams("game", TEXT).0],
		};
		assert_eq!(
			manager
				.joins(("roofs_01", 0, 0), SeamEdge::East, false)
				.unwrap(),
			["mod_1"]
		);
		assert_eq!(
			manager
				.joins(("roofs_01", 3, 0), SeamEdge::South, false)
				.unwrap(),
			["roofs_01_1"]
		);
	}

	#[test]
	fn other_versions_and_broken_files_read_nothing_or_what_came_before() {
		assert_eq!(read_seams("game", "seams { VERSION = 2, }").1.len(), 1);
		assert_eq!(read_seams("game", "seams { }").1.len(), 1);
		let (set, problems) = read_seams(
			"game",
			"seams { VERSION = 1, tileset { name = a, tile { xy = 0x0, east { b =, } } tile { xy = oops, } } }",
		);
		assert_eq!((set.tile_count(), problems.len()), (1, 1));
		assert_eq!(split_sprite_name("roofs_01_13"), Some(("roofs_01", 5, 1)));
		assert_eq!(split_sprite_name("nounderscore"), None);
		assert_eq!(split_sprite_name("a_-3"), None);
	}
}
