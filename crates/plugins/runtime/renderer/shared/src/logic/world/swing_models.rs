//! The model of a door or gate at a time of its swing: the mesh of the install, the pose of its clip, and the picture the stock's model camera makes of
//! it (spec `spec/render/object-animations.md` OA3, OA4; `objects.md` D2a).
//!
//! A runtime door (a standard or pair door of `fixtures_doors_01` and `_02`) is skinned with the picture of its group's west-open sprite; a gate, the
//! bathroom doors and the shack door have a texture in their mesh file.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pz_assets::{RgbaImage, decode_png};
use pz_data_tiles::companion::{
	SPRITE_MODELS_FILE, STOCK_MEDIA_FOLDER, STOCK_SOURCE, read_sprite_models,
};

use crate::models::{ModelPicture, Placement, draw_model, posed_positions, read_glb};
use crate::sprites::SpriteImage;

/// The sprite sheets have 8 columns of tiles; a tile's number is `column + 8 row` (tile-definitions.md C1).
const SHEET_COLUMNS: i32 = 8;
/// Where the mesh files lie in the install, below the media folder.
const MESH_FOLDER: [&str; 2] = ["models_X", "IsoObject"];
const MESH_EXTENSION: &str = "glb";
/// In a group of four tiles (west closed, north closed, west open, north open) the skin is the third: the west open picture (objects.md D2a).
const SKIN_PLACE_IN_GROUP: i32 = 2;
const OPEN_PLACE_IN_GROUP: i32 = 2;
const NORTH_PLACE_IN_GROUP: i32 = 1;

/// How one sprite's model is posed, placed and skinned.
#[derive(Debug, Clone, PartialEq)]
struct SwingRow {
	mesh: String,
	placement: Placement,
	/// The sprite whose picture is the skin; `None` for a mesh that carries its own texture.
	skin: Option<String>,
}

/// The sprites whose object swings when toggled, and the model of each.
#[derive(Debug, Clone, Default)]
pub struct SwingModels {
	rows: HashMap<String, SwingRow>,
	mesh_folder: PathBuf,
}

impl SwingModels {
	/// Reads `media/spriteModels.txt` of an install; a missing or unreadable file gives no swings.
	pub fn open(install: &Path) -> SwingModels {
		let media = install.join(STOCK_MEDIA_FOLDER);
		let text = std::fs::read(media.join(SPRITE_MODELS_FILE))
			.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
			.unwrap_or_default();
		SwingModels::from_text(
			&text,
			MESH_FOLDER.iter().fold(media, |folder, part| folder.join(part)),
		)
	}

	/// Reads the text of a sprite model file; the mesh files are looked for in `mesh_folder`.
	pub fn from_text(
		text: &str,
		mesh_folder: PathBuf,
	) -> SwingModels {
		let (set, _problems) = read_sprite_models(STOCK_SOURCE, text);
		let rows = set
			.all_tiles()
			.filter(|(.., model)| model.animation.is_some())
			.filter_map(|(tileset, column, row, model)| {
				let number = column + SHEET_COLUMNS * row;
				let row_data = SwingRow {
					mesh: model.mesh_name()?,
					placement: Placement {
						translate: model.translate,
						rotate_degrees: model.rotate,
					},
					skin: model.runtime.as_deref().and_then(group_start_offset).map(|offset| {
						format!("{tileset}_{}", number - offset + SKIN_PLACE_IN_GROUP)
					}),
				};
				Some((format!("{tileset}_{number}"), row_data))
			})
			.collect();
		SwingModels {
			rows,
			mesh_folder,
		}
	}

	/// Whether the sprite is a tile whose object swings.
	pub fn has_model(
		&self,
		sprite_name: &str,
	) -> bool {
		self.rows.contains_key(sprite_name)
	}

	/// The sprite whose picture the model of this sprite is skinned with; `None` for a sprite that is not a runtime door or has a mesh texture.
	pub fn skin_sprite(
		&self,
		sprite_name: &str,
	) -> Option<&str> {
		self.rows.get(sprite_name)?.skin.as_deref()
	}

	/// What the stock's model camera draws for the sprite's object with the clip `clip` played to `seconds`; `skin` is the picture of
	/// [`SwingModels::skin_sprite`]. `None` when the sprite has no model, the file cannot be used or a skin is needed and not given.
	pub fn picture_at(
		&self,
		sprite_name: &str,
		skin: Option<&SpriteImage>,
		clip: &str,
		seconds: f32,
	) -> Option<ModelPicture> {
		let row = self.rows.get(sprite_name)?;
		let path = self.mesh_folder.join(format!("{}.{MESH_EXTENSION}", row.mesh));
		let mesh = read_glb(&std::fs::read(path).ok()?).ok()?;
		let texture = match &row.skin {
			Some(_) => frame_texture(skin?),
			None => decode_png(&mesh.texture_png).ok()?,
		};
		let positions = posed_positions(&mesh, Some(clip), seconds);
		draw_model(&mesh, &positions, &texture, row.placement)
	}

	/// The picture of the sprite at rest: the clip and time its entry names, which `from_text` does not keep, are read here as the first frame of `clip`.
	pub fn rest_picture(
		&self,
		sprite_name: &str,
		skin: Option<&SpriteImage>,
		clip: &str,
	) -> Option<ModelPicture> {
		self.picture_at(sprite_name, skin, clip, 0.0)
	}
}

/// How many tiles a runtime door's tile lies after the first of its group of four: west closed 0, north closed 1, west open 2, north open 3.
fn group_start_offset(runtime: &str) -> Option<i32> {
	let words: Vec<&str> = runtime.split_whitespace().collect();
	let (edge, state) = match words[..] {
		["standard_door", edge, state] | ["pair_door", _, edge, state] => (edge, state),
		_ => return None,
	};
	let open = if state == "open" {
		OPEN_PLACE_IN_GROUP
	} else {
		0
	};
	let north = if edge == "n" {
		NORTH_PLACE_IN_GROUP
	} else {
		0
	};
	Some(open + north)
}

/// A sprite's picture laid in its whole frame as an image the mesh's texture coordinates read.
fn frame_texture(image: &SpriteImage) -> RgbaImage {
	let (frame_width, frame_height) = (image.frame.0 as usize, image.frame.1 as usize);
	let mut pixels = vec![0u8; frame_width * frame_height * 4];
	for row in 0..image.height as usize {
		let frame_y = image.offset.1 + row as i32;
		if !(0..frame_height as i32).contains(&frame_y) {
			continue;
		}
		for column in 0..image.width as usize {
			let frame_x = image.offset.0 + column as i32;
			if !(0..frame_width as i32).contains(&frame_x) {
				continue;
			}
			let from = (row * image.width as usize + column) * 4;
			let to = (frame_y as usize * frame_width + frame_x as usize) * 4;
			pixels[to..to + 4].copy_from_slice(&image.rgba[from..from + 4]);
		}
	}
	RgbaImage {
		width: frame_width as u32,
		height: frame_height as u32,
		pixels,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const MODELS: &str = "spriteModel { VERSION = 1, tileset { name = fixtures_doors_01,
		tile { xy = 4 5, runtime = standard_door w closed, }
		tile { xy = 5 5, runtime = standard_door n closed, }
		tile { xy = 6 5, runtime = standard_door w open, }
		tile { xy = 7 5, runtime = standard_door n open, } }
		tileset { name = fixtures_doors_fences_01,
		tile { xy = 4 1, modelScript = Base.fixtures_doors_fences_01_12, animation = Open, animationTime = 0, }
		tile { xy = 5 1, modelScript = Base.fixtures_doors_fences_01_13, } } }";

	// spec: objects.md D2a: the skin of every door of a group of four is the picture of its west open sprite.
	#[test]
	fn every_runtime_door_of_a_group_is_skinned_with_the_west_open_sprite() {
		let models = SwingModels::from_text(MODELS, PathBuf::new());
		for name in ["fixtures_doors_01_44", "_45", "_46", "_47"].map(|name| {
			if name.starts_with('_') {
				format!("fixtures_doors_01{name}")
			} else {
				name.to_owned()
			}
		}) {
			assert_eq!(models.skin_sprite(&name), Some("fixtures_doors_01_46"), "{name}");
		}
	}

	// spec: OA1: a gate swings only with an animation name, and carries its own texture.
	#[test]
	fn a_gate_with_an_animation_has_a_model_and_no_skin_sprite() {
		let models = SwingModels::from_text(MODELS, PathBuf::new());
		assert!(models.has_model("fixtures_doors_fences_01_12"));
		assert_eq!(models.skin_sprite("fixtures_doors_fences_01_12"), None);
		assert!(!models.has_model("fixtures_doors_fences_01_13"));
	}
}
