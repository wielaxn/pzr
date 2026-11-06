//! What the client knows about a tile beyond its definition: the companion tile geometry file overrides the tile's
//! `Surface` and marks the tiles painted in the late furniture pass (spec `spec/render/objects.md` P2, T1, and
//! `spec/data/tile-definitions.md` C5).

use std::collections::HashMap;
use std::path::Path;

use pz_data_tiles::Sprite;
use pz_data_tiles::companion::{
	GEOMETRY_FILE, GeometryManager, STOCK_MEDIA_FOLDER, STOCK_SOURCE, read_geometry,
};

const SURFACE_KEY: &str = "Surface";
const TRANSLUCENT_KEY: &str = "Translucent";
const TRANSLUCENT_VALUE: &str = "true";
/// The stock sheets have 8 columns of tiles; a tile's number is `column + 8 row` (tile-definitions.md C1).
const SHEET_COLUMNS: i32 = 8;

/// What the geometry file says about one tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct GeometryProperties {
	surface: Option<i32>,
	translucent: bool,
}

/// The geometry file's per-tile properties, found by sprite name.
#[derive(Debug, Clone, Default)]
pub struct TileGeometry {
	by_sprite: HashMap<String, GeometryProperties>,
}

impl TileGeometry {
	/// Reads `media/tileGeometry.txt` of an install; a missing or unreadable file gives no overrides.
	pub fn open(install: &Path) -> TileGeometry {
		let path = install.join(STOCK_MEDIA_FOLDER).join(GEOMETRY_FILE);
		let text = std::fs::read(path)
			.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
			.unwrap_or_default();
		TileGeometry::from_text(&text)
	}

	/// Reads the text of a geometry file.
	pub fn from_text(text: &str) -> TileGeometry {
		let (set, _problems) = read_geometry(STOCK_SOURCE, text);
		let manager = GeometryManager { sets: vec![set] };
		let by_sprite = manager.sets[0]
			.all_tiles()
			.map(|(tileset, column, row, _)| {
				let name = format!("{tileset}_{}", column + SHEET_COLUMNS * row);
				let property = |key| manager.tile_property(tileset, column, row, key);
				let properties = GeometryProperties {
					surface: property(SURFACE_KEY).and_then(|v| v.trim().parse().ok()),
					translucent: property(TRANSLUCENT_KEY) == Some(TRANSLUCENT_VALUE),
				};
				(name, properties)
			})
			.collect();
		TileGeometry { by_sprite }
	}

	/// The `Surface` the geometry file gives a sprite, which wins over the tile definition's.
	pub fn surface_override(&self, sprite_name: &str) -> Option<i32> {
		self.by_sprite.get(sprite_name)?.surface
	}

	/// Whether the sprite's tile has the geometry property `Translucent` (painted in the late furniture pass).
	pub fn is_translucent(&self, sprite_name: &str) -> bool {
		self.by_sprite
			.get(sprite_name)
			.is_some_and(|p| p.translucent)
	}
}

/// Tile definition properties that decide how objects stack (objects.md P2).
const TABLE_PROPERTY: &str = "IsTable";
const TABLE_TOP_PROPERTY: &str = "IsTableTop";
const SURFACE_OFFSET_PROPERTY: &str = "IsSurfaceOffset";
/// The stock files spell the counter property `Countertop`; the spec names it `CounterTop`.
const COUNTER_TOP_PROPERTIES: [&str; 2] = ["Countertop", "CounterTop"];

/// How one object takes part in stacking: what it needs from its tile (objects.md P2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StackFacts {
	pub is_table: bool,
	pub is_table_top: bool,
	pub is_counter_top: bool,
	pub is_surface_offset: bool,
	/// The client's `Surface` of the sprite: the geometry file's value when it has one, else the definition's.
	pub surface: i32,
}

impl StackFacts {
	/// The facts of a sprite given its name, its definition and the geometry file.
	pub fn of_sprite(name: &str, sprite: &Sprite, geometry: &TileGeometry) -> StackFacts {
		let definition_surface = sprite
			.property(SURFACE_KEY)
			.and_then(|v| v.trim().parse().ok())
			.unwrap_or(0);
		StackFacts {
			is_table: sprite.property(TABLE_PROPERTY).is_some(),
			is_table_top: sprite.property(TABLE_TOP_PROPERTY).is_some(),
			is_counter_top: COUNTER_TOP_PROPERTIES
				.iter()
				.any(|key| sprite.property(key).is_some()),
			is_surface_offset: sprite.property(SURFACE_OFFSET_PROPERTY).is_some(),
			surface: geometry
				.surface_override(name)
				.unwrap_or(definition_surface),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const GEOMETRY: &str = "tileGeometry { VERSION = 2, tileset { name = furniture_storage_01,
		tile { xy = 1x6, properties { Surface = 35, Translucent = true, } }
		tile { xy = 2x6, properties { Translucent = true, } } } }";

	#[test]
	fn the_geometry_file_gives_surface_and_the_late_pass_flag_by_sprite_name() {
		let geometry = TileGeometry::from_text(GEOMETRY);
		// column 1 of row 6 is tile number 49
		assert_eq!(
			geometry.surface_override("furniture_storage_01_49"),
			Some(35)
		);
		assert!(geometry.is_translucent("furniture_storage_01_49"));
		assert_eq!(geometry.surface_override("furniture_storage_01_50"), None);
		assert!(geometry.is_translucent("furniture_storage_01_50"));
		assert!(!geometry.is_translucent("walls_exterior_house_01_0"));
	}
}
