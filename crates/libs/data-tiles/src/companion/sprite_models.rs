//! `spriteModels.txt` (spec tile-definitions.md C6): the 3D model a tile shows instead of its flat picture (floor
//! models and doors). Client only.

use super::grammar::{
	AddressForm, CompanionBlock, NumberForm, read_address, read_companion_text, read_version,
};
use super::tileset::{FileRead, TileDataSet, read_tilesets};

/// C2: the only version read.
const ONLY_VERSION: i32 = 1;
/// C1: the sheet has 8 columns (the sprite name is `<tileset>_<column + 8 row>`).
const SHEET_COLUMNS: i32 = 8;
/// C6: the defaults of values a tile does not write.
const DEFAULT_SCALE: f32 = 1.0;
const DEFAULT_ANIMATION_TIME: f32 = -1.0;
/// C6: what a runtime door model has in common.
const RUNTIME_SCALE: f32 = 2.0 / 3.0;
const RUNTIME_ANIMATION_TIME: f32 = 0.0;
const CLOSED_DOOR_ANIMATION: &str = "Open";
const OPEN_DOOR_ANIMATION: &str = "Close";
const MODEL_SCRIPT_MODULE: &str = "Base";

/// C6: the measured translation and rotation (degrees) of the runtime doors, by kind and edge.
const RUNTIME_DOORS: [(&str, &str, [f32; 3], [f32; 3]); 6] = [
	("standard_door", "n", [-0.383, 0.0, -0.445], [0.0, 0.0, 0.0]),
	(
		"standard_door",
		"w",
		[-0.469, 0.0, -0.375],
		[0.0, 90.0, 0.0],
	),
	("pair_door left", "n", [0.100, 0.0, -0.470], [0.0, 0.0, 0.0]),
	(
		"pair_door right",
		"n",
		[-0.117, 0.0, -0.470],
		[0.0, 0.0, 0.0],
	),
	(
		"pair_door left",
		"w",
		[-0.492, 0.0, -0.100],
		[0.0, 90.0, 0.0],
	),
	(
		"pair_door right",
		"w",
		[-0.490, 0.0, 0.100],
		[0.0, 90.0, 0.0],
	),
];

/// The mesh file (without its extension) of a runtime standard door by edge, in `media/models_X/IsoObject`.
const STANDARD_DOOR_MESHES: [(&str, &str); 2] = [("w", "door_w_se"), ("n", "door_n_sw")];
/// The mesh file of a runtime pair door leaf is `door_pair_<side>_<edge>`.
const PAIR_DOOR_MESH_PREFIX: &str = "door_pair";

/// The model a sprite shows.
#[derive(Debug, Clone, PartialEq)]
pub struct SpriteModel {
	pub model_script: String,
	pub texture: Option<String>,
	pub translate: [f32; 3],
	pub rotate: [f32; 3],
	pub scale: f32,
	pub animation: Option<String>,
	pub animation_time: f32,
	/// The runtime text (`standard_door w closed`) of a model made from it.
	pub runtime: Option<String>,
}

impl SpriteModel {
	/// The name of the mesh file (`media/models_X/IsoObject/<name>.glb`) the model is drawn from: the model script's own name for a tile that
	/// lists one, the door mesh of its kind and edge for a runtime door.
	pub fn mesh_name(&self) -> Option<String> {
		let Some(runtime) = &self.runtime else {
			let script = self.model_script.as_str();
			return Some(script.rsplit_once('.').map_or(script, |(_, name)| name).to_owned());
		};
		let words: Vec<&str> = runtime.split_whitespace().collect();
		match words[..] {
			["standard_door", edge, _] => STANDARD_DOOR_MESHES
				.iter()
				.find(|(door_edge, _)| *door_edge == edge)
				.map(|(_, mesh)| (*mesh).to_owned()),
			// pzr:dev D1321 a pair door leaf swings from the mesh of its side and edge in every state; the install also has two `_open` pair meshes whose use is not measured
			["pair_door", side, edge, _] => Some(format!("{PAIR_DOOR_MESH_PREFIX}_{side}_{edge}")),
			_ => None,
		}
	}
}

pub type SpriteModelSet = TileDataSet<SpriteModel>;

/// C6: reads one file. A tile with neither explicit values nor a known runtime text gets no model.
pub fn read_sprite_models(source: &str, text: &str) -> FileRead<SpriteModel> {
	let Some(top) = read_companion_text(text) else {
		return (TileDataSet::empty(source), Vec::new());
	};
	if read_version(&top) != Some(ONLY_VERSION) {
		let problem = "sprite models: the version is missing or not 1, nothing is read".to_owned();
		return (TileDataSet::empty(source), vec![problem]);
	}
	read_tilesets(source, &top, |tileset, tile| {
		let text = tile.value("xy").ok_or("a tile has no xy")?;
		let address = read_address(text, AddressForm::SeparatedByBlank)
			.ok_or_else(|| format!("bad tile address {text:?}"))?;
		Ok(read_model(tileset, tile, address)?.map(|model| (address, model)))
	})
}

fn read_model(
	tileset: &str,
	tile: &CompanionBlock,
	(column, row): (i32, i32),
) -> Result<Option<SpriteModel>, String> {
	if let Some(runtime) = tile.value("runtime") {
		return Ok(runtime_model(runtime.trim(), (tileset, column, row)));
	}
	let Some(script) = tile.value("modelScript") else {
		return Ok(None);
	};
	let numbers = NumberForm::DecimalSeparatedByBlank;
	let vector = |key: &str| -> Result<[f32; 3], String> {
		match tile.value(key) {
			Some(text) => numbers
				.read_vector(text)
				.ok_or_else(|| format!("bad {key} {text:?}")),
			None => Ok([0.0; 3]),
		}
	};
	let number = |key: &str, default: f32| -> Result<f32, String> {
		match tile.value(key) {
			Some(text) => numbers
				.read_number(text)
				.ok_or_else(|| format!("bad {key} {text:?}")),
			None => Ok(default),
		}
	};
	let text = |key: &str| tile.value(key).map(str::to_owned);
	Ok(Some(SpriteModel {
		model_script: script.to_owned(),
		texture: text("texture"),
		translate: vector("translate")?,
		rotate: vector("rotate")?,
		scale: number("scale", DEFAULT_SCALE)?,
		animation: text("animation"),
		animation_time: number("animationTime", DEFAULT_ANIMATION_TIME)?,
		runtime: None,
	}))
}

/// C6: the model of a runtime text: `standard_door` or `pair_door` (then `left` or `right`), the edge `w` or `n`,
/// the state `closed` or `open`. `None` for any other text. The model script is named after the sprite.
fn runtime_model(runtime: &str, (tileset, column, row): (&str, i32, i32)) -> Option<SpriteModel> {
	let words: Vec<&str> = runtime.split_whitespace().collect();
	let (kind, edge, state) = match words[..] {
		["standard_door", edge, state] => ("standard_door".to_owned(), edge, state),
		["pair_door", side, edge, state] => (format!("pair_door {side}"), edge, state),
		_ => return None,
	};
	let (_, _, translate, rotate) = RUNTIME_DOORS
		.iter()
		.find(|(door, door_edge, _, _)| *door == kind && *door_edge == edge)?;
	let animation = match state {
		"closed" => CLOSED_DOOR_ANIMATION,
		"open" => OPEN_DOOR_ANIMATION,
		_ => return None,
	};
	Some(SpriteModel {
		model_script: format!(
			"{MODEL_SCRIPT_MODULE}.{tileset}_{}",
			column + SHEET_COLUMNS * row
		),
		texture: None,
		translate: *translate,
		rotate: *rotate,
		scale: RUNTIME_SCALE,
		animation: Some(animation.to_owned()),
		animation_time: RUNTIME_ANIMATION_TIME,
		runtime: Some(words.join(" ")),
	})
}

/// The sprite model data sets in list order: the stock set `game` first, then the enabled mods in their order.
#[derive(Debug, Clone, Default)]
pub struct SpriteModelManager {
	pub sets: Vec<SpriteModelSet>,
}

impl SpriteModelManager {
	/// C8: a sprite's model is taken from the first set that has one for it (stock wins).
	pub fn model(&self, tileset: &str, column: i32, row: i32) -> Option<&SpriteModel> {
		self.sets
			.iter()
			.find_map(|set| set.tile(tileset, column, row))
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const TEXT: &str = "spriteModel { VERSION = 1, tileset { name = radio_01,
        tile { xy = 0 0, modelScript = Base.Radio, translate = 0.0000 0.0000 -0.1400, rotate = 180.0 0 180.0, scale = 1.5, }
        tile { xy = 1 0, modelScript = Base.Radio, texture = Red, animation = Spin, animationTime = 0.5, }
        tile { xy = 2 0, translate = 1 1 1, }
        tile { xy = 3 1, runtime = standard_door w closed, }
        tile { xy = 4 1, runtime = pair_door right n open, }
        tile { xy = 5 1, runtime = pair_door sideways n open, }
        tile { xy = 6 1, runtime = standard_door n half, } } }";

	#[test]
	fn explicit_values_keep_their_defaults_for_what_the_tile_leaves_out() {
		let (set, problems) = read_sprite_models("game", TEXT);
		assert!(problems.is_empty());
		let first = set.tile("radio_01", 0, 0).unwrap();
		assert_eq!(first.model_script, "Base.Radio");
		assert_eq!(
			(first.translate, first.rotate, first.scale),
			([0.0, 0.0, -0.14], [180.0, 0.0, 180.0], 1.5)
		);
		assert_eq!(
			(
				first.texture.as_deref(),
				first.animation.as_deref(),
				first.animation_time
			),
			(None, None, -1.0)
		);
		let second = set.tile("radio_01", 1, 0).unwrap();
		assert_eq!((second.translate, second.scale), ([0.0; 3], 1.0));
		assert_eq!(
			(
				second.texture.as_deref(),
				second.animation.as_deref(),
				second.animation_time
			),
			(Some("Red"), Some("Spin"), 0.5)
		);
	}

	#[test]
	fn the_mesh_of_a_model_is_its_script_name_or_the_door_mesh_of_its_kind() {
		let (set, _) = read_sprite_models("game", TEXT);
		assert_eq!(set.tile("radio_01", 0, 0).unwrap().mesh_name().as_deref(), Some("Radio"));
		assert_eq!(set.tile("radio_01", 3, 1).unwrap().mesh_name().as_deref(), Some("door_w_se"));
		assert_eq!(
			set.tile("radio_01", 4, 1).unwrap().mesh_name().as_deref(),
			Some("door_pair_right_n")
		);
	}

	#[test]
	fn runtime_doors_take_the_measured_values_and_their_name_from_the_sprite() {
		let (set, _) = read_sprite_models("game", TEXT);
		let door = set.tile("radio_01", 3, 1).unwrap();
		assert_eq!(door.model_script, "Base.radio_01_11");
		assert_eq!(
			(door.translate, door.rotate),
			([-0.469, 0.0, -0.375], [0.0, 90.0, 0.0])
		);
		assert_eq!(
			(
				door.animation.as_deref(),
				door.animation_time,
				door.texture.clone()
			),
			(Some("Open"), 0.0, None)
		);
		assert!((door.scale - 0.666_667).abs() < 1e-6);
		assert_eq!(door.runtime.as_deref(), Some("standard_door w closed"));
		let pair = set.tile("radio_01", 4, 1).unwrap();
		assert_eq!(
			(pair.translate, pair.animation.as_deref()),
			([-0.117, 0.0, -0.470], Some("Close"))
		);
	}

	#[test]
	fn a_tile_with_no_model_script_or_an_unknown_runtime_text_gets_no_model() {
		let (set, problems) = read_sprite_models("game", TEXT);
		assert!(problems.is_empty());
		assert_eq!(set.tile_count(), 4);
		assert!(set.tile("radio_01", 2, 0).is_none());
		assert!(set.tile("radio_01", 5, 1).is_none() && set.tile("radio_01", 6, 1).is_none());
	}

	#[test]
	fn the_first_set_in_list_order_gives_the_model_and_bad_files_are_read_as_far_as_they_go() {
		let modded = "spriteModel { VERSION = 1, tileset { name = radio_01, tile { xy = 0 0, modelScript = Base.Mod, } } }";
		let manager = SpriteModelManager {
			sets: vec![
				read_sprite_models("game", TEXT).0,
				read_sprite_models("mod", modded).0,
			],
		};
		assert_eq!(
			manager.model("radio_01", 0, 0).unwrap().model_script,
			"Base.Radio"
		);
		assert!(manager.model("radio_01", 9, 9).is_none());
		assert_eq!(read_sprite_models("game", "s { VERSION = 2, }").1.len(), 1);
		let (set, problems) = read_sprite_models(
			"game",
			"s { VERSION = 1, tileset { name = a, tile { xy = 0 0, modelScript = M, } tile { xy = 1 0, modelScript = M, scale = big, } } }",
		);
		assert_eq!((set.tile_count(), problems.len()), (1, 1));
	}
}
