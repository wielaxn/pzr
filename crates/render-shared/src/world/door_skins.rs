//! The closed west-edge doors and the picture the stock draws for them (spec `spec/render/objects.md` D2, D2a, ledger
//! `render.objects.door.001`).
//!
//! The stock draws a door with a sprite model as a mesh skinned with one picture of its sheet, and that picture is as bright as the
//! closed north-edge door. The flat closed west-edge sprite was shaded darker by hand, so the stock's west door is brighter than its
//! sprite. The closed north-edge picture put on the west edge (turned left to right) is within 7 of 255 of the stock's door, so that is
//! what the renderer draws for the mesh.

use std::collections::HashMap;
use std::path::Path;

use pz_data_tiles::companion::{
	SPRITE_MODELS_FILE, STOCK_MEDIA_FOLDER, STOCK_SOURCE, read_sprite_models,
};

/// The model text of a closed west-edge door: `standard_door w closed`, or `pair_door left w closed` and `pair_door right w closed`.
const CLOSED_WEST_SUFFIX: &str = " w closed";
/// The sheets have 8 columns of tiles; a tile's number is `column + 8 row` (tile-definitions.md C1).
const SHEET_COLUMNS: i32 = 8;
/// In a group of four tiles (west closed, north closed, west open, north open) the closed north-edge door is the next tile.
const NORTH_CLOSED_AFTER_WEST_CLOSED: i32 = 1;

/// For each closed west-edge door sprite, the closed north-edge sprite of its group whose picture the stock's mesh shows.
#[derive(Debug, Clone, Default)]
pub struct DoorSkins {
	north_picture_of: HashMap<String, String>,
}

impl DoorSkins {
	/// Reads `media/spriteModels.txt` of an install; a missing or unreadable file gives no doors.
	pub fn open(install: &Path) -> DoorSkins {
		let path = install.join(STOCK_MEDIA_FOLDER).join(SPRITE_MODELS_FILE);
		let text = std::fs::read(path)
			.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
			.unwrap_or_default();
		DoorSkins::from_text(&text)
	}

	/// Reads the text of a sprite model file.
	pub fn from_text(text: &str) -> DoorSkins {
		let (set, _problems) = read_sprite_models(STOCK_SOURCE, text);
		let north_picture_of = set
			.all_tiles()
			.filter(|(_, _, _, model)| {
				model
					.runtime
					.as_deref()
					.is_some_and(|runtime| runtime.ends_with(CLOSED_WEST_SUFFIX))
			})
			.map(|(tileset, column, row, _)| {
				let number = column + SHEET_COLUMNS * row;
				(
					format!("{tileset}_{number}"),
					format!("{tileset}_{}", number + NORTH_CLOSED_AFTER_WEST_CLOSED),
				)
			})
			.collect();
		DoorSkins { north_picture_of }
	}

	/// The closed north-edge sprite to draw (turned left to right) in place of a closed west-edge door sprite; `None` for any other sprite.
	pub fn north_picture_for(&self, sprite_name: &str) -> Option<&str> {
		self.north_picture_of.get(sprite_name).map(String::as_str)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const MODELS: &str = "spriteModel { VERSION = 1, tileset { name = fixtures_doors_01,
		tile { xy = 4 5, runtime = standard_door w closed, }
		tile { xy = 5 5, runtime = standard_door n closed, }
		tile { xy = 6 5, runtime = standard_door w open, } }
		tileset { name = fixtures_doors_02,
		tile { xy = 0 5, runtime = pair_door right w closed, } } }";

	#[test]
	fn only_closed_west_doors_get_the_next_sprite_of_their_group_as_skin() {
		let skins = DoorSkins::from_text(MODELS);
		// column 4 of row 5 is tile 44, the `r_doorway` door
		assert_eq!(
			skins.north_picture_for("fixtures_doors_01_44"),
			Some("fixtures_doors_01_45")
		);
		assert_eq!(
			skins.north_picture_for("fixtures_doors_02_40"),
			Some("fixtures_doors_02_41")
		);
		assert_eq!(skins.north_picture_for("fixtures_doors_01_45"), None);
		assert_eq!(skins.north_picture_for("fixtures_doors_01_46"), None);
	}
}
