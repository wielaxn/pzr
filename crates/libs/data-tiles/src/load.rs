//! Building the sprite name table from the stock and mod tile files, then the start-up changes (spec
//! tile-definitions.md F3 to F11, V1 to V4, E1, L1, L2, L5).

use std::collections::HashSet;
use std::hash::Hash;
use std::path::{Path, PathBuf};

use super::file::{TilesetRecord, read_tile_file};
use super::registry::{ENTITY_SCRIPT_KEY, ValueRegistry};
use super::rules::{SpriteMap, run_tileset_rules};
use super::shared::Shared;
use super::sprite::Sprite;

/// F3: the stock files in load order with their file numbers (`None`: a patch file).
pub const STOCK_TILE_FILES: [(&str, Option<i32>); 7] = [
	("newtiledefinitions.tiles", Some(1)),
	("tiledefinitions_erosion.tiles", Some(2)),
	("tiledefinitions_overlays.tiles", Some(4)),
	("tiledefinitions_b42chunkcaching.tiles", Some(5)),
	("tiledefinitions_noiseworks.patch.tiles", None),
	("jumbo_trees_big.tiles", Some(6)),
	("jumbo_trees.tiles", Some(8)),
];
/// The folder of the stock files below the install root.
pub const STOCK_TILE_FOLDER: &str = "media/tile_definitions";
/// F5: id spacing of file 1, and the base and spacing of the other files.
const FIRST_FILE_TILESET_SPAN: i32 = 1024;
const OTHER_FILES_BASE: i32 = 1_048_576;
const OTHER_FILE_SPAN: i32 = 262_144;
const OTHER_FILE_TILESET_SPAN: i32 = 512;
const FIRST_FILE_NUMBER: i32 = 1;
const SECOND_FILE_NUMBER: i32 = 2;
/// F9: the stand-in tree added after the stock files.
const STAND_IN_TREE: &str = "jumbo_tree_01_0";
const STAND_IN_TREE_ID: i32 = 1_841_152;
const STAND_IN_TREE_SIZE: &str = "4";
/// F10: mod file numbers and the `mod.info` line naming a tile file.
const MOD_FILE_NUMBERS: std::ops::RangeInclusive<i32> = 100..=8189;
const TILEDEF_LINE_KEY: &str = "tiledef";
const PATCH_SUFFIX: &str = ".patch";
/// L1, L2, L5.
const NEVER_CUTAWAY_PREFIX: &str = "fixtures_railings_01";
const MISSING_TILE_NAME: &str = "media/ui/missing-tile.png";
const LOOKUP_SPRITE_ID: i32 = 20_000_000;
const EMPTY_NAME_ID: i32 = -1;

/// One tile file to read: its bytes, its file number (`None` for a patch file).
#[derive(Debug, Clone)]
pub struct TileFileInput {
	pub label: String,
	pub bytes: Vec<u8>,
	pub number: Option<i32>,
}

/// The sprites an entity's `SpriteConfig` rows name (E1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntitySprites {
	pub entity: String,
	pub sprites: Vec<String>,
}

/// The sprite name table after start-up, by name.
#[derive(Debug, Clone, Default)]
pub struct SpriteTable {
	pub sprites: SpriteMap,
	pub problems: Vec<String>,
}

/// The stock files of an install (F3), in load order; a missing file is skipped.
pub fn stock_tile_files(install: &Path) -> Vec<TileFileInput> {
	let folder = install.join(STOCK_TILE_FOLDER);
	STOCK_TILE_FILES
		.iter()
		.filter_map(|(name, number)| {
			let bytes = std::fs::read(folder.join(name)).ok()?;
			Some(TileFileInput {
				label: (*name).to_owned(),
				bytes,
				number: *number,
			})
		})
		.collect()
}

/// F10: the tile files named by `tiledef=<name> <number>` lines of the mods' `mod.info` files (mod folders in load
/// order, each with the `mod.info` and `media` folder to read); a number already used is skipped.
pub fn mod_tile_files(mod_folders: &[PathBuf], problems: &mut Vec<String>) -> Vec<TileFileInput> {
	let mut used: Vec<i32> = Vec::new();
	let mut files = Vec::new();
	for folder in mod_folders {
		let Ok(info) = std::fs::read_to_string(folder.join("mod.info")) else {
			continue;
		};
		for (name, number) in info.lines().filter_map(tiledef_line) {
			if used.contains(&number) || !MOD_FILE_NUMBERS.contains(&number) {
				problems.push(format!(
					"tile file {name}: file number {number} is used already or out of range"
				));
				continue;
			}
			used.push(number);
			let Ok(bytes) = std::fs::read(folder.join("media").join(format!("{name}.tiles")))
			else {
				continue;
			};
			let patch = name.ends_with(PATCH_SUFFIX);
			files.push(TileFileInput {
				label: name.to_owned(),
				bytes,
				number: (!patch).then_some(number),
			});
		}
	}
	files
}

fn tiledef_line(line: &str) -> Option<(&str, i32)> {
	let (key, value) = line.split_once('=')?;
	if key.trim() != TILEDEF_LINE_KEY {
		return None;
	}
	let mut words = value.split_whitespace();
	let (name, number, rest) = (words.next()?, words.next()?, words.next());
	rest.is_none().then_some(())?;
	Some((name, number.parse().ok()?))
}

/// F5.
fn sprite_id(file_number: i32, tileset_number: i32, tile: i32) -> i32 {
	if file_number == FIRST_FILE_NUMBER {
		(tileset_number - 1) * FIRST_FILE_TILESET_SPAN + tile
	} else {
		OTHER_FILES_BASE
			+ (file_number - SECOND_FILE_NUMBER) * OTHER_FILE_SPAN
			+ (tileset_number - 1) * OTHER_FILE_TILESET_SPAN
			+ tile
	}
}

/// Builds the table: stock files, the stand-in tree, mod files, entity sprites, then L1, L2, L5.
pub fn load_sprite_table(
	stock: &[TileFileInput],
	mods: &[TileFileInput],
	entities: &[EntitySprites],
) -> SpriteTable {
	let mut table = SpriteTable::default();
	let read = |files: &[TileFileInput],
	            problems: &mut Vec<String>|
	 -> Vec<(Option<i32>, Vec<TilesetRecord>)> {
		files
			.iter()
			.map(|f| {
				let file = read_tile_file(&f.bytes, f.number.unwrap_or(SECOND_FILE_NUMBER));
				if file.stopped_early {
					problems.push(format!("tile file {} stopped early", f.label));
				}
				(f.number, file.tilesets)
			})
			.collect()
	};
	let stock = read(stock, &mut table.problems);
	let mods = read(mods, &mut table.problems);
	let mut registry = ValueRegistry::default();
	stock
		.iter()
		.chain(&mods)
		.for_each(|(_, tilesets)| registry.note_tilesets(tilesets));
	let entity_names: Vec<String> = entities.iter().map(|e| e.entity.clone()).collect();
	registry.add_fixed_values(&entity_names);
	for (number, tilesets) in &stock {
		read_file_tilesets(&mut table.sprites, &registry, *number, tilesets);
	}
	add_stand_in_tree(&mut table.sprites, &registry);
	for (number, tilesets) in &mods {
		read_file_tilesets(&mut table.sprites, &registry, *number, tilesets);
	}
	apply_entity_sprites(&mut table.sprites, &registry, entities);
	apply_start_up_flags(&mut table.sprites);
	add_name_table_extras(&mut table.sprites);
	share_equal_sets(&mut table.sprites);
	table
}

/// Makes the sprites that have the same properties (or the same flags) hold one copy of them: some 60,000 sprites have a few hundred flag sets and
/// some 8,000 property sets between them.
// pzr:opt D424 sprites with equal properties or flags share one copy of them, so the tile definitions take a fraction of the memory (the same values are read; tile definitions tests, boot probe rows)
fn share_equal_sets(sprites: &mut SpriteMap) {
	let mut properties = HashSet::new();
	let mut flags = HashSet::new();
	for sprite in sprites.values_mut() {
		sprite.properties = one_copy_of(&mut properties, std::mem::take(&mut sprite.properties));
		sprite.flags = one_copy_of(&mut flags, std::mem::take(&mut sprite.flags));
	}
}

/// The copy of `set` that `seen` already holds when it holds one equal to it; else `set`, now noted in `seen`.
fn one_copy_of<T: Hash + Eq>(seen: &mut HashSet<Shared<T>>, set: Shared<T>) -> Shared<T> {
	if let Some(held) = seen.get(&set) {
		return held.clone();
	}
	seen.insert(set.clone());
	set
}

/// F4, F6, F7.
fn read_file_tilesets(
	sprites: &mut SpriteMap,
	registry: &ValueRegistry,
	number: Option<i32>,
	tilesets: &[TilesetRecord],
) {
	for tileset in tilesets {
		let mut pass = Vec::new();
		for (m, pairs) in tileset.tiles.iter().enumerate() {
			let name = format!("{}_{m}", tileset.name);
			let sprite = match number {
				None => match sprites.get_mut(&name) {
					Some(existing) => existing,
					None => continue,
				},
				Some(file) => {
					let id = sprites.get(&name).map_or_else(
						|| sprite_id(file, tileset.number, m as i32),
						|earlier| earlier.id,
					);
					sprites.insert(name.clone(), Sprite::for_tile(&name, id));
					sprites
						.get_mut(&name)
						.expect("the sprite was just inserted")
				}
			};
			sprite.apply_pairs(registry, &tileset.name, pairs);
			pass.push(name);
		}
		run_tileset_rules(sprites, &pass, registry);
	}
}

/// F9.
fn add_stand_in_tree(sprites: &mut SpriteMap, registry: &ValueRegistry) {
	let mut tree = Sprite::for_tile(STAND_IN_TREE, STAND_IN_TREE_ID);
	tree.object_type = Some(super::names::object_type("tree"));
	tree.set(registry, "tree", STAND_IN_TREE_SIZE);
	tree.set_flag("blocksight");
	sprites.insert(STAND_IN_TREE.to_owned(), tree);
}

/// E1.
fn apply_entity_sprites(
	sprites: &mut SpriteMap,
	registry: &ValueRegistry,
	entities: &[EntitySprites],
) {
	for entity in entities {
		for name in &entity.sprites {
			if let Some(sprite) = sprites.get_mut(name) {
				sprite.set(registry, ENTITY_SCRIPT_KEY, &entity.entity);
				sprite.set_flag("EntityScript");
			}
		}
	}
}

/// L1, L2 (on the server no sprite has a texture, so none keeps `HasLightOnSprite`).
fn apply_start_up_flags(sprites: &mut SpriteMap) {
	let light = super::names::flag("HasLightOnSprite");
	for (name, sprite) in sprites.iter_mut() {
		if name.starts_with(NEVER_CUTAWAY_PREFIX) {
			sprite.set_flag("NeverCutaway");
		}
		sprite.flags.remove(&light);
	}
}

/// L5: the empty-name sprite and the missing-tile stand-in.
fn add_name_table_extras(sprites: &mut SpriteMap) {
	let mut empty = Sprite {
		name: Some(String::new()),
		id: EMPTY_NAME_ID,
		..Sprite::default()
	};
	empty.set_flag("invisible");
	sprites.insert(String::new(), empty);
	let missing = Sprite {
		name: None,
		id: LOOKUP_SPRITE_ID,
		..Sprite::default()
	};
	sprites.insert(MISSING_TILE_NAME.to_owned(), missing);
}
