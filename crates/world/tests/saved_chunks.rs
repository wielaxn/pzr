//! Saves read only (step W11, `docs/design/world.md` section 3.7): the golden worlds' chunk files load into the world and read
//! back as the decoded files say, and the saved placement files give the placements the codec reads.
//!
//! Expected values come from the decoded files and from tile definitions read here by the test, not from the loader. Every test
//! is skipped, with a message, when the install or the golden worlds are not on this machine.

mod common;

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use common::{erosion_off, install};
use pz_core::hash::sha256_hex;
use pz_data::script::script_sources;
use pz_data_maps::basements::read_saved_basements;
use pz_data_tiles::{Sprite, load_sprite_table, read_entity_sprites, stock_tile_files};
use pz_entities::Entities;
use pz_probe_kit::config::repo_root;
use pz_save::chunk::{CHUNK_SIDE, ChunkFile};
use pz_save::item::{ItemKind, KindTable};
use pz_save::object::{ObjectBody, ObjectKind as SavedKind, SquareObject};
use pz_save::world::WorldDictionary;
use pz_world::edit::ListPlace;
use pz_world::terrain::{ChunkOrigin, ObjectData};
use pz_world::{
	BasementSource, ChunkPos, ObjectKind, SquareArea, SquarePos, WorldBuilder, WorldLoad, WorldMap,
	WorldRecipe, WorldSeed, WorldView,
};

const GOLDEN_SAVES: &str = ".local/golden/save";
const SAVED_WORLDS: [&str; 3] = ["s1", "s2", "s2a"];
const PLACEMENT_FILES: &str = ".local/golden/basement_saves";
const ITEM_CLASSES: &str = "item_classes.tsv";
const SEED: &str = "pzr";
/// The numbers of the spec (`spec/save/chunk-files.md`): chunk files in the three first golden worlds, squares in them.
const GOLDEN_CHUNK_FILES: usize = 1_344;
const GOLDEN_SQUARES: usize = 95_344;
const GOLDEN_PLACEMENT_FILES: usize = 61;
const WORLD_BUILD_THREADS: usize = 4;

fn save_folder(name: &str) -> Option<PathBuf> {
	let folder = repo_root().join(GOLDEN_SAVES).join(name).join("world");
	if folder.join("WorldDictionary.bin").is_file() {
		Some(folder)
	} else {
		eprintln!("skipped: the golden world {name} is not on this machine");
		None
	}
}

/// Every chunk position the save has a file for, ascending by chunk y then x.
fn saved_chunks(folder: &Path) -> Vec<ChunkPos> {
	let mut found = Vec::new();
	for column in fs::read_dir(folder.join("map"))
		.expect("the map folder")
		.flatten()
	{
		let Ok(cx) = column.file_name().to_string_lossy().parse::<i32>() else {
			continue;
		};
		for row in fs::read_dir(column.path())
			.expect("a column folder")
			.flatten()
		{
			let name = row.file_name().to_string_lossy().into_owned();
			if let Some(Ok(cy)) = name.strip_suffix(".bin").map(str::parse::<i32>) {
				found.push((cx, cy));
			}
		}
	}
	found.sort_by_key(|&(cx, cy)| (cy, cx));
	found
}

fn world_over_save(install: &Path, folder: Option<&Path>) -> WorldMap {
	let mut recipe = WorldRecipe::new(install, erosion_off());
	recipe.seed = WorldSeed::new(SEED);
	recipe.save = folder.map(Path::to_owned);
	WorldBuilder::build(recipe).expect("the world builds")
}

/// The item kinds as the oracle's item dump labels them: a second source for the kinds the overlay works out from the scripts.
fn oracle_item_kinds(dictionary: &WorldDictionary) -> KindTable {
	let text = fs::read_to_string(repo_root().join(GOLDEN_SAVES).join(ITEM_CLASSES))
		.expect("the oracle's item classes");
	let labels: HashMap<&str, ItemKind> = text
		.lines()
		.filter_map(|line| {
			let (full_type, label) = line.split_once('\t')?;
			let kind = match label {
				"ComboItem" | "DrainableComboItem" | "WeaponPart" => ItemKind::Plain,
				"Food" => ItemKind::Food,
				"Clothing" => ItemKind::Clothing,
				"AlarmClockClothing" => ItemKind::AlarmClockClothing,
				"HandWeapon" => ItemKind::Weapon,
				"InventoryContainer" => ItemKind::Container,
				"Literature" => ItemKind::Literature,
				"Key" => ItemKind::Key,
				"Moveable" => ItemKind::Moveable,
				"Radio" => ItemKind::Radio,
				"AlarmClock" => ItemKind::AlarmClock,
				"MapItem" | "AnimalInventoryItem" => ItemKind::Opaque,
				_ => return None,
			};
			Some((full_type, kind))
		})
		.collect();
	let mut table = KindTable::default();
	for entry in &dictionary.items {
		let kind = dictionary
			.item_full_type(entry.id)
			.and_then(|full| labels.get(full.as_str()).copied());
		if let Some(kind) = kind {
			table.insert(entry.id, kind);
		}
	}
	table
}

/// Sprite id to tile name, from the tile definitions as the test reads them (the lowest name when several share an id).
fn sprite_names(install: &Path) -> HashMap<i32, String> {
	let entities = read_entity_sprites(&script_sources(install, &[])).expect("entity sprites");
	let table = load_sprite_table(&stock_tile_files(install), &[], &entities);
	let mut by_id: HashMap<i32, String> = HashMap::new();
	for (name, sprite) in &table.sprites {
		let Sprite { id, .. } = sprite;
		match by_id.get(id) {
			Some(known) if known <= name => {}
			_ => {
				by_id.insert(*id, name.clone());
			}
		}
	}
	by_id
}

/// What a saved object should read back as: picture name, attached names, in the special list.
struct Expected {
	sprite: String,
	attached: Vec<String>,
	special: bool,
}

fn expected_object(object: &SquareObject, names: &HashMap<i32, String>) -> Option<Expected> {
	let name = |id: i32| match id {
		-1 => String::new(),
		id => names
			.get(&id)
			.cloned()
			.unwrap_or_else(|| panic!("saved sprite id {id} has a tile definition")),
	};
	let (sprite, attached) = match &object.body {
		ObjectBody::NotSaved => return None,
		ObjectBody::Tile(tile) => (
			tile.common.sprite,
			tile.common
				.attached_sprites
				.iter()
				.flatten()
				.map(|a| a.sprite)
				.collect::<Vec<_>>(),
		),
		ObjectBody::FloorItem(_) | ObjectBody::Barricade(_) => (-1, Vec::new()),
	};
	Some(Expected {
		sprite: name(sprite),
		attached: attached.into_iter().map(name).collect(),
		special: object.in_special_list,
	})
}

/// The squares of a decoded file by (level, y, x): the order the world reads a chunk in.
fn file_squares(file: &ChunkFile) -> BTreeMap<(i32, usize, usize), &pz_save::chunk::Square> {
	let mut squares = BTreeMap::new();
	for (index, column) in file.columns.iter().enumerate() {
		let (x, y) = (index / CHUNK_SIDE, index % CHUNK_SIDE);
		for entry in &column.squares {
			squares.insert((entry.level, y, x), &entry.square);
		}
	}
	squares
}

/// Bytes that say what a chunk file holds, in the world's reading order: the chunk, its level span, and per square its place,
/// object count and for each object picture, special flag and attached pictures (by name).
fn expected_bytes(
	pos: ChunkPos,
	file: &ChunkFile,
	names: &HashMap<i32, String>,
	out: &mut Vec<u8>,
) {
	let squares = file_squares(file);
	let levels: Vec<i32> = squares.keys().map(|&(z, _, _)| z).collect();
	put(out, i64::from(pos.0));
	put(out, i64::from(pos.1));
	put(out, i64::from(*levels.iter().min().expect("a square")));
	put(out, i64::from(*levels.iter().max().expect("a square")));
	for (&(z, y, x), square) in &squares {
		let objects: Vec<Expected> = square
			.objects
			.iter()
			.filter_map(|o| expected_object(o, names))
			.collect();
		let (sx, sy) = (pos.0 * 8 + x as i32, pos.1 * 8 + y as i32);
		put_square(out, (sx, sy, z), objects.len());
		for object in &objects {
			put_object(
				out,
				&object.sprite,
				object.special,
				object.attached.iter().map(String::as_str),
			);
		}
	}
}

/// The same bytes read out of the world.
fn world_bytes(world: &WorldMap, positions: &[ChunkPos], out: &mut Vec<u8>) {
	for &pos in positions {
		let chunk = world.chunk(pos).expect("the chunk is loaded");
		put(out, i64::from(pos.0));
		put(out, i64::from(pos.1));
		put(out, i64::from(*chunk.levels().start()));
		put(out, i64::from(*chunk.levels().end()));
		for z in chunk.levels() {
			for square in chunk.squares(z) {
				let at = square.pos();
				put_square(out, (at.x, at.y, at.z), square.object_count());
				for object in square.objects() {
					let attached: Vec<&str> = object
						.attached()
						.iter()
						.map(|&id| world.tiles().name(id))
						.collect();
					put_object(
						out,
						world.tiles().name(object.sprite()),
						object.flags().has(pz_world::ObjectFlags::SPECIAL),
						attached.into_iter(),
					);
				}
			}
		}
	}
}

fn put(out: &mut Vec<u8>, value: i64) {
	out.extend_from_slice(&value.to_le_bytes());
}

fn put_square(out: &mut Vec<u8>, (x, y, z): (i32, i32, i32), objects: usize) {
	for value in [x, y, z] {
		put(out, i64::from(value));
	}
	put(out, objects as i64);
}

fn put_object<'a>(
	out: &mut Vec<u8>,
	sprite: &str,
	special: bool,
	attached: impl ExactSizeIterator<Item = &'a str>,
) {
	out.extend_from_slice(sprite.as_bytes());
	out.push(0);
	put(out, i64::from(special));
	put(out, attached.len() as i64);
	for name in attached {
		out.extend_from_slice(name.as_bytes());
		out.push(0);
	}
}

/// The kind the world should give a saved class where the world tells the class apart, with how many of each the file holds.
fn census_of_file(file: &ChunkFile, into: &mut BTreeMap<&'static str, usize>) {
	for entry in file.columns.iter().flat_map(|column| &column.squares) {
		for object in &entry.square.objects {
			let ObjectBody::Tile(tile) = &object.body else {
				continue;
			};
			let name = match tile.kind {
				SavedKind::Door(_) => ObjectKind::Door,
				SavedKind::Window(_) => ObjectKind::Window,
				SavedKind::WindowFrame { .. } => ObjectKind::WindowFrame,
				SavedKind::Curtain(_) => ObjectKind::Curtain,
				SavedKind::LightSwitch(_) => ObjectKind::LightSwitch,
				SavedKind::Tree(_) => ObjectKind::Tree,
				SavedKind::Stove(_) => ObjectKind::Stove,
				_ => continue,
			};
			*into.entry(name.lua_name()).or_default() += 1;
		}
	}
}

fn census_of_world(
	world: &WorldMap,
	positions: &[ChunkPos],
	into: &mut BTreeMap<&'static str, usize>,
) {
	for &pos in positions {
		let chunk = world.chunk(pos).expect("loaded");
		for z in chunk.levels() {
			for square in chunk.squares(z) {
				for object in square.objects() {
					let kind = object.kind();
					if matches!(
						kind,
						ObjectKind::Door
							| ObjectKind::Window
							| ObjectKind::WindowFrame
							| ObjectKind::Curtain
							| ObjectKind::LightSwitch
							| ObjectKind::Tree
							| ObjectKind::Stove
					) {
						*into.entry(kind.lua_name()).or_default() += 1;
					}
				}
			}
		}
	}
}

/// The squares of every loaded saved chunk, as positions.
fn all_squares(world: &WorldMap, positions: &[ChunkPos]) -> Vec<SquarePos> {
	let mut squares = Vec::new();
	for &pos in positions {
		let chunk = world.chunk(pos).expect("loaded");
		for z in chunk.levels() {
			squares.extend(chunk.squares(z).map(|square| square.pos()));
		}
	}
	squares
}

#[test]
fn the_golden_chunk_files_load_and_read_back_as_the_decoded_files_say() {
	let Some(install) = install() else { return };
	let names = sprite_names(&install);
	let (mut files, mut squares) = (0, 0);
	for name in SAVED_WORLDS {
		let Some(folder) = save_folder(name) else {
			return;
		};
		let positions = saved_chunks(&folder);
		let dictionary =
			WorldDictionary::decode(&fs::read(folder.join("WorldDictionary.bin")).unwrap())
				.expect("the dictionary");
		let oracle_kinds = oracle_item_kinds(&dictionary);
		let started = Instant::now();
		let mut world = world_over_save(&install, Some(&folder));
		let built = started.elapsed();
		let mut loaded = 0;
		for &pos in &positions {
			let area = SquareArea {
				low: (pos.0 * 8, pos.1 * 8),
				high: (pos.0 * 8 + 7, pos.1 * 8 + 7),
			};
			loaded += world.ensure_area(area).made.len();
		}
		let loading = started.elapsed() - built;
		assert_eq!(
			loaded,
			positions.len(),
			"world {name}: every chunk is made once"
		);
		let (mut expected, mut seen) = (Vec::new(), BTreeMap::new());
		let mut kinds_in_files = BTreeMap::new();
		for &pos in &positions {
			let bytes = fs::read(world.save().unwrap().chunk_path(pos)).unwrap();
			let file = ChunkFile::decode(&bytes, &oracle_kinds).expect("the file decodes");
			let by_overlay = world.save().unwrap().read_chunk(pos).unwrap().unwrap();
			assert_eq!(
				by_overlay, file,
				"world {name} chunk {pos:?}: the item kinds from the scripts equal the oracle's"
			);
			expected_bytes(pos, &file, &names, &mut expected);
			census_of_file(&file, &mut kinds_in_files);
			squares += file_squares(&file).len();
			let chunk = world.chunk(pos).expect("the chunk is loaded");
			assert_eq!(chunk.origin(), ChunkOrigin::FromSave, "{name} {pos:?}");
			assert!(
				!chunk.is_dirty(),
				"{name} {pos:?}: loading leaves the chunk clean"
			);
			assert_eq!(
				chunk.revision(),
				0,
				"{name} {pos:?}: loading is not an edit"
			);
			seen.insert(pos, file);
		}
		files += positions.len();
		let mut actual = Vec::new();
		world_bytes(&world, &positions, &mut actual);
		assert_eq!(
			sha256_hex(&actual),
			sha256_hex(&expected),
			"world {name}: the loaded world and the saved files hold the same content"
		);
		let mut kinds_in_world = BTreeMap::new();
		census_of_world(&world, &positions, &mut kinds_in_world);
		assert_eq!(
			kinds_in_world, kinds_in_files,
			"world {name}: kinds by class"
		);
		let placements = read_saved_basements(&fs::read(folder.join("map_basements.bin")).unwrap())
			.expect("the placement file reads")
			.placements;
		assert_eq!(
			world.basements().placements(),
			placements,
			"world {name}: the save's placement file is used, not the seed"
		);
		eprintln!(
			"world {name}: {} chunks, content hash {}, build {built:?}, load {loading:?}",
			positions.len(),
			&sha256_hex(&actual)[..16]
		);
	}
	assert_eq!(files, GOLDEN_CHUNK_FILES);
	assert_eq!(squares, GOLDEN_SQUARES);
}

#[test]
fn the_squares_of_a_loaded_chunk_have_their_rooms_and_the_flags_the_edit_path_works_out() {
	let (Some(install), Some(folder)) = (install(), save_folder("s1")) else {
		return;
	};
	let positions = saved_chunks(&folder);
	let mut world = world_over_save(&install, Some(&folder));
	for &pos in &positions {
		world.ensure_area(SquareArea {
			low: (pos.0 * 8, pos.1 * 8),
			high: (pos.0 * 8 + 7, pos.1 * 8 + 7),
		});
	}
	let squares = all_squares(&world, &positions);
	let before: Vec<_> = squares
		.iter()
		.map(|&at| {
			let square = world.square(at).expect("loaded");
			(square.flags(), square.room())
		})
		.collect();
	for (&at, (_, room)) in squares.iter().zip(&before) {
		let by_map = world.room_at(at).map(|room| pz_world::RoomId(room.id));
		assert_eq!(*room, by_map, "the room of {at:?} is the map's");
	}
	// Take each square's last object out and put it back through the edit calls: the flags the edit path works out must be the
	// ones the load worked out.
	let last_objects: Vec<Option<(usize, ObjectData)>> = squares
		.iter()
		.map(|&at| {
			let square = world.square(at).expect("loaded");
			let count = square.object_count();
			let last = square.object(count.checked_sub(1)?)?;
			let data = ObjectData {
				sprite: last.sprite(),
				kind: last.kind(),
				flags: last.flags(),
				attached: last.attached().into(),
			};
			Some((count - 1, data))
		})
		.collect();
	let mut entities = Entities::new();
	let mut editor = world.editor(&mut entities);
	for (&at, last) in squares.iter().zip(&last_objects) {
		if let Some((index, data)) = last {
			editor.remove_object(at, *index).expect("removes");
			editor
				.place_object(at, ListPlace::End, data)
				.expect("places");
		}
	}
	let mut checked = 0;
	for ((&at, (flags, _)), last) in squares.iter().zip(&before).zip(&last_objects) {
		if last.is_none() {
			continue;
		}
		assert_eq!(
			world.square(at).expect("still there").flags(),
			*flags,
			"flags of {at:?}"
		);
		checked += 1;
	}
	let with_objects = last_objects.iter().flatten().count();
	assert_eq!(checked, with_objects);
	assert!(checked > 40_000, "checked {checked} squares");
	assert!(
		positions
			.iter()
			.all(|&pos| world.chunk(pos).unwrap().is_dirty())
	);
	for &pos in &positions {
		assert!(world.mark_chunk_saved(pos));
		assert!(!world.chunk(pos).unwrap().is_dirty());
	}
}

#[test]
fn a_chunk_the_save_lacks_is_made_from_the_map_and_a_save_changes_nothing_else() {
	let (Some(install), Some(folder)) = (install(), save_folder("s1")) else {
		return;
	};
	let saved = saved_chunks(&folder);
	let absent = (1_000, 1_000);
	assert!(!saved.contains(&absent));
	let started = Instant::now();
	let mut over_save = world_over_save(&install, Some(&folder));
	let with_save = started.elapsed();
	let opening = Instant::now();
	pz_world::SaveOverlay::open(&folder, &install, &mut Vec::new()).expect("opens");
	eprintln!(
		"opening the save alone (dictionary and item scripts) {:?}",
		opening.elapsed()
	);
	let mut plain = world_over_save(&install, None);
	eprintln!(
		"build over the save {with_save:?}, build without {:?}",
		started.elapsed() - with_save
	);
	let area = SquareArea {
		low: (10_680, 9_366),
		high: (10_720, 9_390),
	};
	for world in [&mut over_save, &mut plain] {
		world.ensure_area(area);
	}
	let made_by = |world: &WorldMap, pos: ChunkPos| world.chunk(pos).map(|chunk| chunk.origin());
	for pos in area.chunks() {
		let expected = if saved.contains(&pos) {
			ChunkOrigin::FromSave
		} else {
			ChunkOrigin::Created
		};
		assert_eq!(made_by(&over_save, pos), Some(expected), "chunk {pos:?}");
		assert_eq!(made_by(&plain, pos), Some(ChunkOrigin::Created));
	}
	assert!(over_save.problems().iter().all(|p| !p.starts_with("save:")));
}

#[test]
fn the_61_saved_placement_files_give_the_placements_the_codec_reads() {
	let Some(install) = install() else { return };
	let folder = repo_root().join(PLACEMENT_FILES);
	let Ok(listing) = fs::read_dir(&folder) else {
		eprintln!("skipped: no saved placement files at {}", folder.display());
		return;
	};
	let mut files: Vec<PathBuf> = listing
		.flatten()
		.map(|entry| entry.path())
		.filter(|path| path.extension().is_some_and(|ext| ext == "bin"))
		.collect();
	files.sort();
	assert_eq!(files.len(), GOLDEN_PLACEMENT_FILES);
	// Each file builds a whole world (about a second in a debug build), so the files are shared among a few threads.
	let threads = WORLD_BUILD_THREADS.min(files.len());
	std::thread::scope(|scope| {
		for share in 0..threads {
			let (files, install) = (&files, &install);
			scope.spawn(move || {
				for file in files.iter().skip(share).step_by(threads) {
					check_placement_file(install, file);
				}
			});
		}
	});
}

/// The world built from one saved placement file has the placements the codec reads from it.
fn check_placement_file(install: &Path, file: &Path) {
	let codec = read_saved_basements(&fs::read(file).unwrap())
		.unwrap_or_else(|e| panic!("{}: {e}", file.display()));
	let mut recipe = WorldRecipe::new(install, erosion_off());
	recipe.basements = BasementSource::SavedFile(file.to_owned());
	let world = WorldBuilder::build(recipe).expect("the world builds");
	assert_eq!(
		world.basements().placements(),
		codec.placements,
		"{}",
		file.display()
	);
}
