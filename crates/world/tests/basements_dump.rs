//! Differential test of step W6 against the oracle run E51 (`map_basements`, seed `pzr`, spec `spec/data/map-extras.md` B7, B8):
//! the buildings, rooms and cells the builder produces, and the squares of the 2,217 chunks the oracle made, equal the run's dump.
//!
//! The dump has no erosion (the oracle ran without world generation), so the world is built with erosion off. Chunks are made
//! one by one in the dump's order (chunk y, then chunk x), because window sprite changes carry from chunk to chunk (map-files O5).
//! Skipped, with a message, when the install or the run is not on this machine.

mod common;

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};

use common::{e51_folder, erosion_off, install, world};
use pz_data_maps::{Building, Room};
use pz_world::{
	BasementSource, BuildingId, ObjectFlags, SquareArea, SquarePos, WorldLoad, WorldMap, WorldView,
};
use serde_json::Value;

const SEED: &str = "pzr";
const BUILDING_MARK: &str = "\"kind\":\"building\"";
const ROOM_MARK: &str = "\"kind\":\"room\"";
const CELL_MARK: &str = "\"kind\":\"cell\"";
const CHUNK_MARK: &str = "\"kind\":\"chunk\"";
const SQUARE_MARK: &str = "\"kind\":\"square\"";
/// E51 (spec B7): the line counts of the dump.
const BUILDING_LINES: usize = 9_976;
const ROOM_LINES: usize = 91_694;
const CELL_LINES: usize = 4_065;
const CHUNKS: usize = 2_217;

/// What the dump holds, by kind.
#[derive(Default)]
struct Dump {
	buildings: Vec<Value>,
	rooms: Vec<Value>,
	cells: Vec<Value>,
	/// The chunk lines keyed (chunk y, chunk x), each with its square lines.
	chunks: BTreeMap<(i64, i64), (Value, Vec<Value>)>,
}

fn read_dump(folder: &std::path::Path) -> Dump {
	let file = std::fs::File::open(folder.join("snapshots.jsonl")).expect("the dump");
	let mut dump = Dump::default();
	let mut current: Option<(i64, i64)> = None;
	for line in BufReader::new(file).lines().map(|l| l.expect("a line")) {
		let kind = [BUILDING_MARK, ROOM_MARK, CELL_MARK, CHUNK_MARK, SQUARE_MARK]
			.into_iter()
			.find(|mark| line.contains(mark));
		let Some(kind) = kind else { continue };
		let value: Value = serde_json::from_str(&line).expect("a JSON line");
		match kind {
			BUILDING_MARK => dump.buildings.push(value),
			ROOM_MARK => dump.rooms.push(value),
			CELL_MARK => dump.cells.push(value),
			CHUNK_MARK => {
				let key = (value["wy"].as_i64().unwrap(), value["wx"].as_i64().unwrap());
				current = Some(key);
				dump.chunks.insert(key, (value, Vec::new()));
			}
			_ => {
				let key = current.expect("a square line follows a chunk line");
				dump.chunks.get_mut(&key).unwrap().1.push(value);
			}
		}
	}
	dump
}

fn ids(value: &Value) -> Vec<String> {
	value
		.as_array()
		.into_iter()
		.flatten()
		.map(|id| id.as_str().unwrap().to_owned())
		.collect()
}

/// The fields of a building line, in the form both sides compare.
fn building_fields(building: &Building, room_ids: Vec<String>, outside_ids: Vec<String>) -> String {
	let b = building.bounds;
	format!(
		"{} {},{},{},{} levels {}..{} basement {} rooms {room_ids:?} outside {outside_ids:?}",
		building.id,
		b.x,
		b.y,
		b.x2,
		b.y2,
		building.min_level,
		building.max_level,
		building.basement
	)
}

fn golden_building_fields(line: &Value) -> String {
	let number = |key: &str| line[key].as_i64().unwrap();
	format!(
		"{} {},{},{},{} levels {}..{} basement {} rooms {:?} outside {:?}",
		line["id"].as_str().unwrap(),
		number("x"),
		number("y"),
		number("x2"),
		number("y2"),
		number("min_level"),
		number("max_level"),
		line["basement"].as_bool().unwrap(),
		ids(&line["rooms"]),
		ids(&line["emptyoutside"]),
	)
}

fn room_fields(room: &Room, building: i64) -> String {
	let b = room.bounds;
	let rects: Vec<[i32; 4]> = room
		.rects
		.iter()
		.map(|r| [r.x, r.y, r.width, r.height])
		.collect();
	format!(
		"{} {:?} level {} rects {rects:?} bounds {},{},{},{} area {} outside {} building {building} objects {:?}",
		room.id,
		room.name,
		room.level,
		b.x,
		b.y,
		b.x2,
		b.y2,
		room.area,
		room.empty_outside,
		room.meta_object_offsets()
	)
}

fn golden_room_fields(line: &Value) -> String {
	let number = |key: &str| line[key].as_i64().unwrap();
	let rects: Vec<Vec<i64>> = line["rects"]
		.as_array()
		.unwrap()
		.iter()
		.map(|r| {
			r.as_array()
				.unwrap()
				.iter()
				.map(|n| n.as_i64().unwrap())
				.collect()
		})
		.collect();
	let objects: Vec<(i64, i64, i64)> = line["objects"]
		.as_array()
		.unwrap()
		.iter()
		.map(|o| {
			(
				o[0].as_i64().unwrap(),
				o[1].as_i64().unwrap(),
				o[2].as_i64().unwrap(),
			)
		})
		.collect();
	format!(
		"{} {:?} level {} rects {rects:?} bounds {},{},{},{} area {} outside {} building {} objects {objects:?}",
		line["id"].as_str().unwrap(),
		line["name"].as_str().unwrap(),
		number("level"),
		number("x"),
		number("y"),
		number("x2"),
		number("y2"),
		number("area"),
		line["emptyoutside"].as_bool().unwrap(),
		line["building"].as_str().unwrap(),
	)
}

fn built_world() -> Option<(WorldMap, Dump)> {
	let (install, folder) = (install()?, e51_folder()?);
	let world = world(install, erosion_off(), SEED, BasementSource::FromSeed);
	Some((world, read_dump(&folder)))
}

/// Agreement of the listed buildings, their rooms and the cells with the dump (B7).
#[test]
fn the_buildings_rooms_and_cells_equal_the_oracle_dump() {
	let Some((world, dump)) = built_world() else {
		return;
	};
	assert_eq!(dump.buildings.len(), BUILDING_LINES);
	assert_eq!(dump.rooms.len(), ROOM_LINES);
	assert_eq!(dump.cells.len(), CELL_LINES);

	let listed: Vec<BuildingId> = world.listed_buildings().collect();
	let mut ours = Vec::new();
	let mut our_rooms = Vec::new();
	for &id in &listed {
		let building = world.building(id);
		let room_ids: Vec<String> = world
			.rooms_of_building(id)
			.map(|r| r.id.to_string())
			.collect();
		let outside: Vec<String> = world
			.outside_areas_of_building(id)
			.map(|r| r.id.to_string())
			.collect();
		ours.push(building_fields(building, room_ids, outside));
		for room in world
			.rooms_of_building(id)
			.chain(world.outside_areas_of_building(id))
		{
			our_rooms.push(room_fields(room, building.id));
		}
	}
	let mut golden: Vec<String> = dump.buildings.iter().map(golden_building_fields).collect();
	let mut golden_rooms: Vec<String> = dump.rooms.iter().map(golden_room_fields).collect();

	// The buildings the placements added end the list, in the dump's order (the map files' own order is informative, R6).
	let added = world.basements().buildings().added;
	assert!(added >= 431, "only {added} buildings added");
	assert_eq!(
		ours[ours.len() - added..],
		golden[golden.len() - added..],
		"the added buildings, in list order"
	);

	let (mut ours_sorted, mut rooms_sorted) = (ours.clone(), our_rooms.clone());
	ours_sorted.sort();
	rooms_sorted.sort();
	golden.sort();
	golden_rooms.sort();
	assert_eq!(ours_sorted.len(), golden.len());
	assert_eq!(rooms_sorted.len(), golden_rooms.len());
	let building_differences: Vec<_> = ours_sorted
		.iter()
		.zip(&golden)
		.filter(|(a, b)| a != b)
		.take(5)
		.collect();
	let room_differences: Vec<_> = rooms_sorted
		.iter()
		.zip(&golden_rooms)
		.filter(|(a, b)| a != b)
		.take(5)
		.collect();
	assert!(
		building_differences.is_empty(),
		"buildings differ: {building_differences:?}"
	);
	assert!(
		room_differences.is_empty(),
		"rooms differ: {room_differences:?}"
	);

	let mut cells_seen = 0;
	for line in &dump.cells {
		let at = (
			line["x"].as_i64().unwrap() as i32,
			line["y"].as_i64().unwrap() as i32,
		);
		let cell = world
			.cell(at)
			.unwrap_or_else(|| panic!("cell {at:?} exists"));
		assert_eq!(
			(cell.room_count as i64, cell.building_count as i64),
			(
				line["rooms"].as_i64().unwrap(),
				line["buildings"].as_i64().unwrap()
			),
			"cell {at:?}"
		);
		cells_seen += 1;
	}
	eprintln!(
		"agreement: {} building lines ({added} added), {} room lines, {cells_seen} cell lines equal the E51 dump",
		listed.len(),
		our_rooms.len()
	);
}

/// One square of a chunk as the dump writes it: room, then each object's shown sprite, kind, attached sprites and special flag.
fn square_fields(world: &WorldMap, square: pz_world::SquareRef<'_>) -> String {
	let room = square.room().map_or(-1, |room| room.0);
	let objects: Vec<String> = square
		.objects()
		.map(|object| {
			let attached: Vec<&str> = object
				.attached()
				.iter()
				.map(|&id| world.tiles().name(id))
				.collect();
			format!(
				"{} {} {attached:?} {}",
				world.tiles().name(object.sprite()),
				object.kind().lua_name(),
				object.flags().has(ObjectFlags::SPECIAL)
			)
		})
		.collect();
	format!("room {room} {objects:?}")
}

fn golden_square_fields(line: &Value) -> String {
	let objects: Vec<String> = line["objects"]
		.as_array()
		.unwrap()
		.iter()
		.map(|o| {
			let attached = ids(&o["a"]);
			format!(
				"{} {} {attached:?} {}",
				o["s"].as_str().unwrap(),
				o["t"].as_str().unwrap(),
				o["sp"].as_bool().unwrap_or(false)
			)
		})
		.collect();
	format!("room {} {objects:?}", line["room"].as_str().unwrap())
}

/// Agreement of the stamped chunks with the dump (B8): every chunk line and every square line.
#[test]
fn the_stamped_chunks_equal_the_oracle_dump() {
	let Some((mut world, dump)) = built_world() else {
		return;
	};
	assert_eq!(dump.chunks.len(), CHUNKS);
	let (mut squares_compared, mut differences) = (0, Vec::new());
	for (&(wy, wx), (chunk_line, square_lines)) in &dump.chunks {
		let (wx, wy) = (wx as i32, wy as i32);
		world.ensure_area(SquareArea {
			low: (wx * 8, wy * 8),
			high: (wx * 8 + 8, wy * 8 + 8),
		});
		let chunk = world.chunk((wx, wy)).expect("the chunk was made");
		let levels = chunk.levels();
		let (low, high) = ((*levels.start()).min(0), (*levels.end()).max(0));
		let mut empty = 0;
		let mut ours: BTreeMap<SquarePos, String> = BTreeMap::new();
		for z in levels {
			for square in chunk.squares(z) {
				if square.object_count() == 0 {
					empty += 1;
				} else {
					ours.insert(square.pos(), square_fields(&world, square));
				}
			}
		}
		let header = |key: &str| chunk_line[key].as_i64().unwrap();
		if (
			header("min_level"),
			header("max_level"),
			header("empty_squares"),
		) != (i64::from(low), i64::from(high), empty)
		{
			differences.push(format!(
				"chunk ({wx}, {wy}): levels/empty squares {low}..{high} {empty}"
			));
		}
		let mut golden: BTreeMap<SquarePos, String> = BTreeMap::new();
		for line in square_lines {
			let at = SquarePos::new(
				line["x"].as_i64().unwrap() as i32,
				line["y"].as_i64().unwrap() as i32,
				line["z"].as_i64().unwrap() as i32,
			);
			golden.insert(at, golden_square_fields(line));
		}
		squares_compared += golden.len();
		for at in golden.keys().chain(ours.keys()) {
			if golden.get(at) != ours.get(at) {
				differences.push(format!(
					"{at}: ours {:?}, oracle {:?}",
					ours.get(at),
					golden.get(at)
				));
			}
		}
	}
	eprintln!(
		"agreement: {CHUNKS} chunks, {squares_compared} squares with objects compared, {} differences",
		differences.len()
	);
	for line in differences.iter().take(10) {
		eprintln!("DIFFERENCE {line}");
	}
	assert!(differences.is_empty(), "{} differences", differences.len());
	assert!(squares_compared > 100_000);
}
