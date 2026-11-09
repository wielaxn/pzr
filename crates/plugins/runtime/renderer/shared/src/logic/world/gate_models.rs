//! The gates and fence doors the stock draws from a 3D model (`media/spriteModels.txt`, `media/models_X/IsoObject`), and the model each one
//! shows (spec `spec/render/objects.md` D2a, `models-scene.md` MS22).
//!
//! The flat sprite of such a tile is a picture the artists made of the model, and it differs from what the stock's model camera draws:
//! the stock's gate panel stands about 8 pixels higher at its hinge post, its chain-link is read through the model's own texture, the
//! halves of a gate of two squares are one model reaching over both, and the model has a depth of its own where the flat sprite has none
//! (so the floors of the squares in front cut the lower part of the flat sprite). Checked on the stock's frames of every gate tile of the
//! sheet placed on bare ground (`r_gate_iso`, run `gates-1`) and of the gates of the map (`r_gate_map_*`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pz_assets::decode_png;
use pz_data_tiles::companion::{
	SPRITE_MODELS_FILE, STOCK_MEDIA_FOLDER, STOCK_SOURCE, read_sprite_models,
};

use crate::models::{ModelPicture, Placement, draw_model, posed_positions, read_glb};

/// The tile sheet the gates are on; the tile sheets of other models (furniture, stairs) are not drawn from their meshes here.
const GATE_SHEET_PREFIX: &str = "fixtures_doors_fences";
/// The sprite sheets have 8 columns of tiles; a tile's number is `column + 8 row` (tile-definitions.md C1).
const SHEET_COLUMNS: i32 = 8;
/// The model script names start with this.
const MODEL_SCRIPT_PREFIX: &str = "Base.";
/// Where the mesh files lie in the install, below the media folder.
const MESH_FOLDER: [&str; 2] = ["models_X", "IsoObject"];
const MESH_EXTENSION: &str = "glb";

/// How one tile's model is posed and placed.
#[derive(Debug, Clone, PartialEq)]
struct GateRow {
	mesh: String,
	placement: Placement,
	clip: Option<String>,
	time: f32,
}

/// The tiles whose sprite the stock draws from a model, and the model of each.
#[derive(Debug, Clone, Default)]
pub struct GateModels {
	rows: HashMap<String, GateRow>,
	mesh_folder: PathBuf,
}

impl GateModels {
	/// Reads `media/spriteModels.txt` of an install; a missing or unreadable file gives no gates.
	pub fn open(install: &Path) -> GateModels {
		let media = install.join(STOCK_MEDIA_FOLDER);
		let text = std::fs::read(media.join(SPRITE_MODELS_FILE))
			.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
			.unwrap_or_default();
		GateModels::from_text(
			&text,
			MESH_FOLDER.iter().fold(media, |folder, part| folder.join(part)),
		)
	}

	/// Reads the text of a sprite model file; the mesh files are looked for in `mesh_folder`.
	pub fn from_text(
		text: &str,
		mesh_folder: PathBuf,
	) -> GateModels {
		let (set, _problems) = read_sprite_models(STOCK_SOURCE, text);
		let rows = set
			.all_tiles()
			.filter(|(tileset, ..)| tileset.starts_with(GATE_SHEET_PREFIX))
			.filter(|(_, _, _, model)| model.runtime.is_none())
			.map(|(tileset, column, row, model)| {
				let row_data = GateRow {
					mesh: model.model_script.trim_start_matches(MODEL_SCRIPT_PREFIX).to_owned(),
					placement: Placement {
						translate: model.translate,
						rotate_degrees: model.rotate,
					},
					clip: model.animation.clone(),
					time: model.animation_time,
				};
				(format!("{tileset}_{}", column + SHEET_COLUMNS * row), row_data)
			})
			.collect();
		GateModels {
			rows,
			mesh_folder,
		}
	}

	/// Whether the sprite is a tile drawn from a model.
	pub fn has_model(
		&self,
		sprite_name: &str,
	) -> bool {
		self.rows.contains_key(sprite_name)
	}

	/// What the stock's model camera draws for the sprite's tile; `None` when the sprite has no model or the model file cannot be used.
	pub fn picture_of(
		&self,
		sprite_name: &str,
	) -> Option<ModelPicture> {
		let row = self.rows.get(sprite_name)?;
		let path = self.mesh_folder.join(format!("{}.{MESH_EXTENSION}", row.mesh));
		let mesh = read_glb(&std::fs::read(path).ok()?).ok()?;
		let texture = decode_png(&mesh.texture_png).ok()?;
		let positions = posed_positions(&mesh, row.clip.as_deref(), row.time);
		draw_model(&mesh, &positions, &texture, row.placement)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const MODELS: &str = "spriteModel { VERSION = 1, tileset { name = fixtures_doors_fences_01,
		tile { xy = 1 16, modelScript = Base.fixtures_doors_fences_01_129, translate = -0.5 0 -0.5, rotate = 0 0 0, scale = 1, animation = Open, animationTime = 0, }
		tile { xy = 3 5, modelScript = Base.fixtures_doors_fences_01_43, translate = 0.57 0 -0.37, rotate = 0 0 0, scale = 1, animation = Open, } }
		tileset { name = fixtures_bathroom_01,
		tile { xy = 0 6, modelScript = Base.fixtures_bathroom_01_48, translate = -0.5 0 -0.5, rotate = 0 0 0, scale = 1, } } }";

	#[test]
	fn only_the_gate_sheet_tiles_that_have_a_model_row_have_one() {
		let gates = GateModels::from_text(MODELS, PathBuf::new());
		// column 1 of row 16 is tile 129, column 3 of row 5 is tile 43 (the far-side half of a gate of two squares)
		assert!(gates.has_model("fixtures_doors_fences_01_129"));
		assert!(gates.has_model("fixtures_doors_fences_01_43"));
		assert!(!gates.has_model("fixtures_doors_fences_01_44"), "no row, no model");
		assert!(!gates.has_model("fixtures_bathroom_01_48"), "other sheets keep their sprites");
	}
}
