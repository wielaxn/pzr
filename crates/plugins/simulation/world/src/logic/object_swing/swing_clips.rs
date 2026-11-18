//! Which sprites swing when their object is toggled and for how long (spec `spec/render/object-animations.md` OA1, OA3): the sprites of the install's
//! `spriteModels.txt` whose model has an animation, and the length of that model's clip.

use std::collections::HashMap;
use std::path::Path;

use pz_data_tiles::companion::{
	SPRITE_MODELS_FILE, STOCK_MEDIA_FOLDER, STOCK_SOURCE, read_sprite_models,
};

/// The sheets have 8 columns of tiles; a tile's number is `column + 8 row` (tile-definitions.md C1).
const SHEET_COLUMNS: i32 = 8;
/// Where the mesh files lie in the install, below the media folder.
const MESH_FOLDER: [&str; 2] = ["models_X", "IsoObject"];
const MESH_EXTENSION: &str = "glb";
/// The clip the door meshes play; its length is the swing's.
const SWING_CLIP: &str = "Open";

/// The length in seconds of the swing of each sprite that has one.
#[derive(Debug, Clone, Default)]
pub struct SwingClips {
	seconds_of: HashMap<String, f32>,
}

impl SwingClips {
	/// Reads `media/spriteModels.txt` and the mesh files of an install; an install without them gives no swings.
	pub fn open(install: &Path) -> SwingClips {
		let media = install.join(STOCK_MEDIA_FOLDER);
		let text = std::fs::read(media.join(SPRITE_MODELS_FILE))
			.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
			.unwrap_or_default();
		let folder = MESH_FOLDER.iter().fold(media, |folder, part| folder.join(part));
		SwingClips::from_text(&text, |mesh| {
			let bytes = std::fs::read(folder.join(format!("{mesh}.{MESH_EXTENSION}"))).ok()?;
			clip_length(&bytes)
		})
	}

	/// Reads the text of a sprite model file; `length_of_mesh` gives the length of the swing clip of a mesh file, by the mesh's name.
	pub fn from_text(
		text: &str,
		mut length_of_mesh: impl FnMut(&str) -> Option<f32>,
	) -> SwingClips {
		let (set, _problems) = read_sprite_models(STOCK_SOURCE, text);
		let mut lengths: HashMap<String, Option<f32>> = HashMap::new();
		let mut seconds_of = HashMap::new();
		for (tileset, column, row, model) in set.all_tiles() {
			if model.animation.is_none() {
				continue;
			}
			let Some(mesh) = model.mesh_name() else {
				continue;
			};
			let length = *lengths.entry(mesh.clone()).or_insert_with(|| length_of_mesh(&mesh));
			if let Some(length) = length.filter(|length| *length > 0.0) {
				seconds_of.insert(format!("{tileset}_{}", column + SHEET_COLUMNS * row), length);
			}
		}
		SwingClips {
			seconds_of,
		}
	}

	/// The length of the swing of the object that shows this sprite; `None` when the sprite has no animated model.
	pub fn seconds_of(
		&self,
		sprite_name: &str,
	) -> Option<f32> {
		self.seconds_of.get(sprite_name).copied()
	}

	/// How many sprites swing.
	pub fn len(&self) -> usize {
		self.seconds_of.len()
	}

	pub fn is_empty(&self) -> bool {
		self.seconds_of.is_empty()
	}
}

/// The length of the swing clip of a binary glTF file.
fn clip_length(bytes: &[u8]) -> Option<f32> {
	let file = pz_data_models::glb::read_glb(bytes).ok()?;
	file.clips.iter().find(|clip| clip.name == SWING_CLIP).map(|clip| clip.duration_seconds())
}

#[cfg(test)]
mod tests {
	use super::*;

	const MODELS: &str = "spriteModel { VERSION = 1, tileset { name = fixtures_doors_01,
		tile { xy = 0 5, runtime = standard_door w closed, }
		tile { xy = 1 5, runtime = standard_door n closed, } }
		tileset { name = fixtures_doors_fences_01,
		tile { xy = 4 1, modelScript = Base.fixtures_doors_fences_01_12, animation = Open, animationTime = 0, }
		tile { xy = 5 1, modelScript = Base.fixtures_doors_fences_01_13, } }
		tileset { name = other,
		tile { xy = 0 0, modelScript = Base.NoFile, animation = Open, } } }";

	fn lengths(mesh: &str) -> Option<f32> {
		match mesh {
			"door_w_se" => Some(0.4583),
			"door_n_sw" => Some(0.4583),
			"fixtures_doors_fences_01_12" => Some(0.5),
			_ => None,
		}
	}

	// spec: OA1: only a model with an animation swings; OA3: the clip's length.
	#[test]
	fn the_sprites_with_an_animated_model_swing_for_the_length_of_their_mesh_clip() {
		let clips = SwingClips::from_text(MODELS, lengths);
		assert_eq!(clips.seconds_of("fixtures_doors_01_40"), Some(0.4583));
		assert_eq!(clips.seconds_of("fixtures_doors_01_41"), Some(0.4583));
		assert_eq!(clips.seconds_of("fixtures_doors_fences_01_12"), Some(0.5));
		assert_eq!(clips.seconds_of("fixtures_doors_fences_01_13"), None, "no animation name");
		assert_eq!(clips.seconds_of("other_0"), None, "no mesh file");
		assert_eq!(clips.len(), 3);
	}
}
