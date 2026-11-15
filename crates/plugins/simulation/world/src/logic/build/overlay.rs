//! A save's overlay on the world (`docs/design/world.md` section 3.7), read only.
//!
//! A saved chunk file is a complete record that takes the place of making the chunk: the squares, their objects in list
//! order and the sprites attached to them come from the file, the rooms from the map files as for any chunk, and the square
//! flags are worked out by the chunk's own rule (the one the edit calls use). A chunk the save lacks is made as usual. A
//! save's placement file replaces drawing the basements (see [`SaveOverlay::basements_file`]).
//!
//! What the world keeps of a saved object is its picture, its kind, its place in the special list and its attached
//! sprites; a saved world item keeps a picture-less place in its square's list and its record in the chunk
//! ([`SavedFloorItem`]). Everything else the codec reads stays in the file and is not held by the world yet (spec `spec/save/chunk-files.md`):
//! containers and the items in them, mod data, names, state of doors, windows and machines, dead bodies,
//! hutch animals, the entity blocks (kept as bytes by the codec), the natural-ground state of each square, the roof,
//! seen and burnt-out marks, and the chunk-wide tails. Writing a chunk back (the step after this) has to carry them.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pz_data::script::script_sources;
use pz_data_items::items::load_items;
use pz_data_maps::MetaGrid;
use pz_save::chunk::{CHUNK_SIDE, ChunkFile, LevelSquare};
use pz_save::item::{ItemKind, KindTable};
use pz_save::object::{AttachedSprite, ObjectBody, ObjectKind as SavedKind, SquareObject};
use pz_save::world::WorldDictionary;

use super::builder::WorldBuildError;
use super::create::{MadeChunk, outdoor_columns, room_of_square};
use crate::objects::ObjectKind;
use crate::terrain::{Chunk, ChunkOrigin, ObjectData, ObjectFlags, SavedFloorItem};
use crate::tiles::TileCatalog;
use crate::view::{ChunkPos, LocalPos, SpriteId};

/// Files and folders of a world save the overlay reads.
const CHUNK_FOLDER: &str = "map";
const CHUNK_SUFFIX: &str = ".bin";
const PLACEMENT_FILE: &str = "map_basements.bin";
const DICTIONARY_FILE: &str = "WorldDictionary.bin";
/// The namespace the item scripts give their types (`Base.Axe` is `base:` for the item type, `base:food` and so on).
const ITEM_TYPE_NAMESPACE: &str = "base:";

/// The name of the picture of an object that has none: a floor item or a barricade is drawn from other data. It is the name
/// erosion gives the empty picture of a plant in winter.
const NO_PICTURE: &str = "";
/// What a sprite id that no tile definition has is called, so the object keeps a place and the problem is reported.
const UNKNOWN_SPRITE_PREFIX: &str = "unknown_saved_sprite_";

/// A world save on disk, read only: its chunk files, its placement file and the item kinds its dictionary names.
#[derive(Debug, Clone)]
pub struct SaveOverlay {
	folder: PathBuf,
	kinds: KindTable,
}

impl SaveOverlay {
	/// Opens a save folder (the one that holds `map/` and `WorldDictionary.bin`). The item kinds that decide how item records
	/// are laid out come from the dictionary's item types and the install's item scripts; a save without a dictionary keeps
	/// every item record as bytes. Things that were not as expected go to `problems`.
	pub fn open(
		folder: &Path,
		install: &Path,
		problems: &mut Vec<String>,
	) -> Result<SaveOverlay, WorldBuildError> {
		if !folder.is_dir() {
			return Err(WorldBuildError {
				message: format!("save folder {} is not a folder", folder.display()),
			});
		}
		let kinds = item_kinds(folder, install, problems);
		Ok(SaveOverlay {
			folder: folder.to_owned(),
			kinds,
		})
	}

	/// The save's placement file when it has one: the basements are then read from it and not drawn (design 3.7).
	pub fn basements_file(&self) -> Option<PathBuf> {
		let file = self.folder.join(PLACEMENT_FILE);
		file.is_file().then_some(file)
	}

	/// The file a chunk is saved in, whether it exists or not.
	pub fn chunk_path(
		&self,
		pos: ChunkPos,
	) -> PathBuf {
		self.folder
			.join(CHUNK_FOLDER)
			.join(pos.0.to_string())
			.join(format!("{}{CHUNK_SUFFIX}", pos.1))
	}

	/// Whether the save has a file for the chunk.
	pub fn has_chunk(
		&self,
		pos: ChunkPos,
	) -> bool {
		self.chunk_path(pos).is_file()
	}

	/// The decoded chunk file; `None` when the save has no file for it, an error text when the file cannot be read or decoded
	/// (a file that fails its length or checksum is refused).
	pub fn read_chunk(
		&self,
		pos: ChunkPos,
	) -> Option<Result<ChunkFile, String>> {
		let path = self.chunk_path(pos);
		let bytes = match fs::read(&path) {
			Ok(bytes) => bytes,
			Err(error) if error.kind() == ErrorKind::NotFound => return None,
			Err(error) => return Some(Err(format!("{}: {error}", path.display()))),
		};
		Some(self.decode_chunk(&bytes).map_err(|e| format!("{}: {e}", path.display())))
	}

	/// Decodes the bytes of a chunk file with the item kinds of this save (a file that fails its length or checksum is refused).
	pub fn decode_chunk(
		&self,
		bytes: &[u8],
	) -> Result<ChunkFile, String> {
		ChunkFile::decode(bytes, &self.kinds).map_err(|error| error.to_string())
	}

	/// The chunk a saved file describes, with rooms from the map files. `None` when the save has no file for it; an error text
	/// when the file is unusable (the world then makes the chunk from the map).
	pub(crate) fn load_chunk(
		&self,
		grid: &MetaGrid,
		tiles: &mut TileCatalog,
		pos: ChunkPos,
	) -> Option<Result<MadeChunk, String>> {
		let file = match self.read_chunk(pos)? {
			Ok(file) => file,
			Err(problem) => return Some(Err(problem)),
		};
		Some(Ok(chunk_from_file(&file, grid, tiles, pos)))
	}
}

/// The kind of item record each registry id of the dictionary has, from the item scripts' types.
fn item_kinds(
	folder: &Path,
	install: &Path,
	problems: &mut Vec<String>,
) -> KindTable {
	let Some(dictionary) = read_dictionary(folder, problems) else {
		return KindTable::default();
	};
	let scripts = match load_items(&script_sources(install, &[])) {
		Ok(scripts) => scripts,
		Err(error) => {
			problems.push(format!(
				"save: item scripts could not be read ({error}); item records stay bytes"
			));
			return KindTable::default();
		}
	};
	let mut table = KindTable::default();
	for entry in &dictionary.items {
		let kind = dictionary
			.item_full_type(entry.id)
			.and_then(|full_type| scripts.catalog.get(&full_type).cloned())
			.and_then(|script| item_kind_of(script.item_type()));
		if let Some(kind) = kind {
			table.insert(entry.id, kind);
		}
	}
	table
}

fn read_dictionary(
	folder: &Path,
	problems: &mut Vec<String>,
) -> Option<WorldDictionary> {
	let path = folder.join(DICTIONARY_FILE);
	let bytes = match fs::read(&path) {
		Ok(bytes) => bytes,
		Err(error) => {
			problems.push(format!("save: {}: {error}; item records stay bytes", path.display()));
			return None;
		}
	};
	match WorldDictionary::decode(&bytes) {
		Ok(dictionary) => Some(dictionary),
		Err(error) => {
			problems.push(format!("save: {}: {error}; item records stay bytes", path.display()));
			None
		}
	}
}

/// An item with no type key is a plain item; a type the item records do not know leaves its records as bytes.
fn item_kind_of(script_type: Option<&str>) -> Option<ItemKind> {
	let Some(script_type) = script_type else {
		return Some(ItemKind::Plain);
	};
	let name = script_type.strip_prefix(ITEM_TYPE_NAMESPACE).unwrap_or(script_type);
	ItemKind::from_script_type(name)
}

/// Makes the world's chunk out of a decoded chunk file. The room of each square and the outdoor columns come from the map
/// files, as for a made chunk; the dirty bit stays clear and the chunk's revision is 0.
pub(crate) fn chunk_from_file(
	file: &ChunkFile,
	grid: &MetaGrid,
	tiles: &mut TileCatalog,
	pos: ChunkPos,
) -> MadeChunk {
	let mut chunk = Chunk::new(pos, ChunkOrigin::FromSave);
	chunk.set_outdoor_columns(outdoor_columns(grid, pos));
	let mut unknown = BTreeSet::new();
	for (index, column) in file.columns.iter().enumerate() {
		let local = column_place(index);
		for LevelSquare {
			level,
			square,
		} in &column.squares
		{
			let mut objects: Vec<ObjectData> = Vec::with_capacity(square.objects.len());
			for object in &square.objects {
				let Some(data) = object_data(object, tiles, &mut unknown) else {
					continue;
				};
				if let ObjectBody::FloorItem(record) = &object.body {
					chunk.keep_saved_floor_item(SavedFloorItem {
						local,
						level: *level,
						index: objects.len(),
						record: (**record).clone(),
					});
				}
				objects.push(data);
			}
			let room = room_of_square(grid, local.in_chunk(pos, *level));
			chunk.insert_square(local, *level, room, &objects, tiles);
		}
	}
	chunk.finish_loading();
	MadeChunk {
		chunk,
		problems: unknown_sprite_problem(pos, &unknown).into_iter().collect(),
	}
}

/// The place in the chunk of the n-th column of a chunk file: the columns run x outer, y inner (spec C2).
pub fn column_place(index: usize) -> LocalPos {
	LocalPos {
		x: (index / CHUNK_SIDE) as u8,
		y: (index % CHUNK_SIDE) as u8,
	}
}

fn unknown_sprite_problem(
	pos: ChunkPos,
	unknown: &BTreeSet<i32>,
) -> Option<String> {
	if unknown.is_empty() {
		return None;
	}
	let ids: Vec<String> = unknown.iter().map(i32::to_string).collect();
	Some(format!(
		"save: chunk {},{} has sprite ids no tile definition has: {}",
		pos.0,
		pos.1,
		ids.join(", ")
	))
}

/// The object a saved entry gives the list; `None` for an object that does not serialise (the reader skips it, spec O4).
fn object_data(
	object: &SquareObject,
	tiles: &mut TileCatalog,
	unknown: &mut BTreeSet<i32>,
) -> Option<ObjectData> {
	let flags = ObjectFlags::special_if(object.in_special_list);
	let (sprite, kind, attached): (i32, ObjectKind, &[AttachedSprite]) = match &object.body {
		ObjectBody::NotSaved => return None,
		ObjectBody::Tile(tile) => (
			tile.common.sprite,
			kind_of_saved(&tile.kind),
			tile.common.attached_sprites.as_deref().unwrap_or_default(),
		),
		ObjectBody::FloorItem(_) => (NO_SPRITE, ObjectKind::WorldItem, &[]),
		ObjectBody::Barricade(_) => (NO_SPRITE, ObjectKind::Plain, &[]),
	};
	Some(ObjectData {
		sprite: sprite_of_id(tiles, sprite, unknown),
		kind,
		flags,
		attached: attached
			.iter()
			.map(|attached| sprite_of_id(tiles, attached.sprite, unknown))
			.collect(),
	})
}

/// The sprite id a saved object has when it has no picture of its own.
const NO_SPRITE: i32 = -1;

/// The catalog id of a saved sprite id (spec tile-definitions F5). An id with no definition keeps a place under a made-up name
/// and is noted in `unknown`.
fn sprite_of_id(
	tiles: &mut TileCatalog,
	id: i32,
	unknown: &mut BTreeSet<i32>,
) -> SpriteId {
	if id == NO_SPRITE {
		return tiles.intern(NO_PICTURE);
	}
	match tiles.table().with_id(id) {
		Some(key) => SpriteId(key),
		None => {
			unknown.insert(id);
			tiles.intern(&format!("{UNKNOWN_SPRITE_PREFIX}{id}"))
		}
	}
}

/// The kind the world gives a saved object. The kinds the world tells apart are the ones the map's tiles make; every other
/// saved class (player-built pieces, traps, generators, compost bins, fires, troughs, hutches, tracks, hooks, broken glass,
/// chargers, floor items and barricades) is a plain object here, its own state staying in the file.
fn kind_of_saved(kind: &SavedKind) -> ObjectKind {
	match kind {
		SavedKind::Jukebox => ObjectKind::Jukebox,
		SavedKind::Curtain(_) => ObjectKind::Curtain,
		SavedKind::Radio(_) => ObjectKind::Radio,
		SavedKind::Television(_) => ObjectKind::Television,
		SavedKind::Barbecue(_) => ObjectKind::Barbecue,
		SavedKind::ClothesDryer(_) => ObjectKind::ClothingDryer,
		SavedKind::ClothesWasher(_) => ObjectKind::ClothingWasher,
		SavedKind::Fireplace(_) => ObjectKind::Fireplace,
		SavedKind::Stove(_) => ObjectKind::Stove,
		SavedKind::Door(_) => ObjectKind::Door,
		SavedKind::Mannequin(_) => ObjectKind::Mannequin,
		SavedKind::Window(_) => ObjectKind::Window,
		SavedKind::Tree(_) => ObjectKind::Tree,
		SavedKind::LightSwitch(_) => ObjectKind::LightSwitch,
		SavedKind::CombinedWasherDryer(_) | SavedKind::StackedWasherDryer(_) => {
			ObjectKind::CombinationWasherDryer
		}
		SavedKind::WindowFrame {
			..
		} => ObjectKind::WindowFrame,
		SavedKind::Plain
		| SavedKind::BrokenGlass
		| SavedKind::PlayerBuilt(_)
		| SavedKind::Trap(_)
		| SavedKind::BatteryCharger(_)
		| SavedKind::Generator(_)
		| SavedKind::CompostBin(_)
		| SavedKind::Fire(_)
		| SavedKind::FeedingTrough(_)
		| SavedKind::Hutch(_)
		| SavedKind::AnimalTrack(_)
		| SavedKind::ButcherHook => ObjectKind::Plain,
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_data_tiles::Sprite;
	use pz_save::chunk::{
		AttachmentState, Blending, ChunkFile, NaturalGround, Square, SquareColumn, SquareExtras,
	};
	use pz_save::object::{Barricade, CommonObject, Door, TileObject};
	use std::collections::HashMap;

	fn catalog() -> TileCatalog {
		let tile = |name: &str, id| (name.to_owned(), Sprite::for_tile(name, id));
		TileCatalog::from_definitions(HashMap::from([
			tile("floors_0", 10),
			tile("walls_0", 11),
			tile("doors_0", 12),
			tile("overlay_0", 13),
		]))
	}

	fn tile_object(
		common: CommonObject,
		kind: SavedKind,
		special: bool,
	) -> SquareObject {
		SquareObject {
			in_special_list: special,
			in_world_item_list: false,
			body: ObjectBody::Tile(Box::new(TileObject {
				common,
				kind,
			})),
		}
	}

	fn plain(sprite: i32) -> SquareObject {
		tile_object(CommonObject::plain(sprite), SavedKind::Plain, false)
	}

	fn door() -> SavedKind {
		SavedKind::Door(Door {
			open: false,
			locked: false,
			north: true,
			health: 500,
			max_health: 500,
			closed_sprite: 12,
			open_sprite: 14,
			key_id: -1,
			locked_by_key: false,
			has_curtain: false,
			curtain_open: false,
			curtain_inside: false,
		})
	}

	fn square(objects: Vec<SquareObject>) -> Square {
		Square {
			natural_ground: NaturalGround::Uninitialised,
			objects,
			overlay_done: true,
			has_roof: false,
			extras: SquareExtras::default(),
			seen: 0,
		}
	}

	/// A chunk file whose squares are given by (column index, level, square).
	fn file_with(squares: Vec<(usize, i32, Square)>) -> ChunkFile {
		let mut columns = vec![SquareColumn::default(); 64];
		for (index, level, square) in squares {
			columns[index].squares.push(LevelSquare {
				level,
				square,
			});
		}
		ChunkFile {
			blending: Blending {
				done_full: false,
				modified_sides: 0x0F,
				done_partial: false,
				depth: None,
			},
			attachments: AttachmentState {
				done_full: true,
				state: 31,
				partial_squares: Vec::new(),
			},
			highest_level: 0,
			lowest_level: 0,
			floor_blood: Vec::new(),
			columns,
			erosion: None,
			generators: Vec::new(),
			loot_respawn_hour: -1,
			spawned_rooms: Vec::new(),
		}
	}

	fn load(
		file: &ChunkFile,
		tiles: &mut TileCatalog,
	) -> MadeChunk {
		let grid = MetaGrid::load(Vec::new());
		chunk_from_file(file, &grid, tiles, (3, 4))
	}

	fn names(
		chunk: &Chunk,
		tiles: &TileCatalog,
		x: u8,
		y: u8,
		z: i32,
	) -> Vec<String> {
		chunk
			.objects_at(
				LocalPos {
					x,
					y,
				},
				z,
			)
			.expect("the square exists")
			.iter()
			.map(|object| tiles.name(object.sprite).to_owned())
			.collect()
	}

	#[test]
	fn columns_run_x_outer_and_objects_keep_their_order_kind_special_flag_and_attached_sprites() {
		let mut tiles = catalog();
		let mut wall = CommonObject::plain(11);
		wall.attached_sprites = Some(vec![AttachedSprite {
			sprite: 13,
			flipped: false,
			copies_target_alpha: false,
			offset_and_tint: None,
			alpha: None,
		}]);
		let file = file_with(vec![
			// Column 10 is x 1, y 2: x is the outer loop.
			(
				10,
				0,
				square(vec![
					plain(10),
					tile_object(wall, SavedKind::Plain, false),
					tile_object(CommonObject::plain(12), door(), true),
				]),
			),
			(10, -1, square(vec![plain(10)])),
		]);
		let made = load(&file, &mut tiles);
		assert!(made.problems.is_empty());
		let chunk = made.chunk;
		assert!(
			chunk.square_exists(
				LocalPos {
					x: 1,
					y: 2
				},
				0
			) && !chunk.square_exists(
				LocalPos {
					x: 2,
					y: 1
				},
				0
			)
		);
		assert_eq!(chunk.levels(), -1..=0);
		assert_eq!(names(&chunk, &tiles, 1, 2, 0), ["floors_0", "walls_0", "doors_0"]);
		let objects = chunk
			.objects_at(
				LocalPos {
					x: 1,
					y: 2,
				},
				0,
			)
			.unwrap();
		assert_eq!(&*objects[1].attached, &[tiles.id("overlay_0").unwrap()]);
		assert_eq!(objects[2].kind, ObjectKind::Door);
		assert!(
			objects[2].flags.has(ObjectFlags::SPECIAL)
				&& !objects[0].flags.has(ObjectFlags::SPECIAL)
		);
		assert!(!chunk.dirty && chunk.revision == 0 && chunk.origin == ChunkOrigin::FromSave);
	}

	#[test]
	fn a_barricade_has_no_picture_an_unsaved_object_is_skipped_and_an_unknown_sprite_is_reported_once()
	 {
		let mut tiles = catalog();
		let barricade = SquareObject {
			in_special_list: false,
			in_world_item_list: false,
			body: ObjectBody::Barricade(Barricade {
				direction: 0,
				plank_health: vec![1000],
				metal_plate_health: 0,
				metal_bar_health: 0,
			}),
		};
		let unsaved = SquareObject {
			in_special_list: false,
			in_world_item_list: false,
			body: ObjectBody::NotSaved,
		};
		let file = file_with(vec![(
			0,
			0,
			square(vec![plain(10), barricade, unsaved, plain(99_999), plain(99_999), plain(-1)]),
		)]);
		let made = load(&file, &mut tiles);
		assert_eq!(made.problems.len(), 1);
		assert!(made.problems[0].contains("99999"));
		assert_eq!(
			names(&made.chunk, &tiles, 0, 0, 0),
			["floors_0", "", "unknown_saved_sprite_99999", "unknown_saved_sprite_99999", ""]
		);
	}

	fn world_item(drop_time: f64) -> SquareObject {
		SquareObject {
			in_special_list: false,
			in_world_item_list: true,
			body: ObjectBody::FloorItem(Box::new(pz_save::object::FloorItem {
				offset: [0.4, 0.5, 0.0],
				display_offset: [0.0, 0.0],
				item: pz_save::item::ItemOrRaw::Raw(vec![1, 2, 3]),
				drop_time,
				ignore_removal_rule: true,
				extended_placement: false,
				entity: None,
			})),
		}
	}

	#[test]
	fn a_saved_world_item_keeps_a_pictureless_place_in_the_list_and_its_record_in_the_chunk() {
		let mut tiles = catalog();
		let file = file_with(vec![
			(0, 0, square(vec![plain(10), world_item(36.5), plain(11), world_item(40.0)])),
			(9, 0, square(vec![plain(10)])),
		]);
		let made = load(&file, &mut tiles);
		assert!(made.problems.is_empty());
		let chunk = made.chunk;
		let objects = chunk
			.objects_at(
				LocalPos {
					x: 0,
					y: 0,
				},
				0,
			)
			.unwrap();
		let kinds: Vec<ObjectKind> = objects.iter().map(|object| object.kind).collect();
		assert_eq!(
			kinds,
			[ObjectKind::Plain, ObjectKind::WorldItem, ObjectKind::Plain, ObjectKind::WorldItem]
		);
		let kept = chunk.saved_floor_items();
		assert_eq!(kept.iter().map(|item| item.index).collect::<Vec<_>>(), [1, 3]);
		assert_eq!(kept[0].record.drop_time, 36.5);
		assert!(kept[0].record.ignore_removal_rule && !kept[0].record.extended_placement);
		assert_eq!(kept[0].record.offset, [0.4, 0.5, 0.0]);
		assert_eq!(
			(kept[1].local, kept[1].level),
			(
				LocalPos {
					x: 0,
					y: 0
				},
				0
			)
		);
		assert!(Chunk::new((0, 0), ChunkOrigin::Created).saved_floor_items().is_empty());
	}
}
