//! Differential test of step W2 (docs/design/world.md section 5): the object lists of the squares that `WorldMap` holds equal the
//! lists the render world wrote into the world gate's `*.squares.json` files, and so do the rooms and buildings of those squares.
//!
//! The squares files hold what `pz-render-shared`'s `WorldSource::square_at` returned for every square of every gate shot
//! (shown sprite and attached sprites of each object, in list order, with the room id and building rectangle of the square). They
//! are made by `python3 tools/parity/render_scene/world_gate.py capture NAME`; this test reads the capture `baseline-a`, or the
//! one named by the environment variable `PZR_WORLD_GATE`. It is skipped, with a message, when the capture or the install is
//! missing. `pz-world` may not depend on the render crates (xtask/src/allowed.rs), so the render side is read from its files.
//!
//! What the render side adds on top of the world's lists is allowed and counted: the tile overlay sprite the overlay tables put
//! in front of an object's attached sprites (spec `spec/render/overlays.md` V3 to V6). Nothing else may differ, except that in
//! the April and October worlds the picture of a plant depends on the order chunks were made in (quirk Q065), which the render
//! process and this test do not share, so the pictures of erosion objects there are not compared.

use std::path::{Path, PathBuf};

use pz_probe_kit::config::{oracle_install, repo_root};
use pz_world::{
	BasementSource, ErosionSetup, ObjectFlags, SquareArea, SquarePos, StartDate, WorldBuilder,
	WorldLoad, WorldMap, WorldRecipe, WorldView,
};
use serde_json::Value;

const GATE_ENV: &str = "PZR_WORLD_GATE";
const DEFAULT_GATE: &str = ".local/engine/world_gate/baseline-a";
const GATE_FILE: &str = "gate.json";
const SQUARES_SUFFIX: &str = ".squares.json";
/// The months whose plant pictures follow the order chunks are made in (the render harness limits these two worlds the same way).
const PLANT_CYCLE_MONTHS: [u32; 2] = [4, 10];
/// The fewest squares the gate must give for the test to mean something.
const LEAST_SQUARES_COMPARED: usize = 5_000;

struct GateFolder {
	name: String,
	erosion: ErosionSetup,
	start_month: u32,
}

fn gate_dir() -> PathBuf {
	std::env::var_os(GATE_ENV)
		.map(PathBuf::from)
		.unwrap_or_else(|| repo_root().join(DEFAULT_GATE))
}

/// The value after a flag in a probe's argument list.
fn argument<'a>(arguments: &'a [String], flag: &str) -> Option<&'a str> {
	let at = arguments.iter().position(|a| a == flag)?;
	arguments.get(at + 1).map(String::as_str)
}

fn erosion_setup_of(arguments: &[String]) -> (ErosionSetup, u32) {
	let mut setup = ErosionSetup::default_in(&repo_root());
	if let Some(clock) = argument(arguments, "--erosion-clock") {
		setup.clock = clock.parse().expect("a whole clock");
	}
	if let Some(text) = argument(arguments, "--start-date") {
		let numbers: Vec<u32> = text
			.split('-')
			.map(|n| n.parse().expect("a number"))
			.collect();
		let (month, day) = (numbers[numbers.len() - 2], numbers[numbers.len() - 1]);
		let year = if numbers.len() == 3 {
			numbers[0] as i32
		} else {
			setup.start.year
		};
		setup.start = StartDate { year, month, day };
	}
	let month = setup.start.month;
	(setup, month)
}

fn gate_folders(gate: &Path) -> Vec<GateFolder> {
	let text = std::fs::read_to_string(gate.join(GATE_FILE)).expect("gate.json of the capture");
	let gate_json: Value = serde_json::from_str(&text).expect("gate.json is JSON");
	gate_json["runs"]
		.as_array()
		.expect("runs")
		.iter()
		.map(|run| {
			let arguments: Vec<String> = run["arguments"]
				.as_array()
				.expect("arguments")
				.iter()
				.map(|a| a.as_str().expect("text").to_owned())
				.collect();
			let (erosion, start_month) = erosion_setup_of(&arguments);
			GateFolder {
				name: run["folder"].as_str().expect("folder").to_owned(),
				erosion,
				start_month,
			}
		})
		.collect()
}

fn squares_files(folder: &Path) -> Vec<PathBuf> {
	let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
		.expect("a gate folder")
		.map(|e| e.expect("entry").path())
		.filter(|p| p.to_string_lossy().ends_with(SQUARES_SUFFIX))
		.collect();
	files.sort();
	files
}

fn read_json(path: &Path) -> Value {
	serde_json::from_str(&std::fs::read_to_string(path).expect("readable")).expect("JSON")
}

fn coordinates(row: &Value) -> SquarePos {
	let at = |i: usize| row[i].as_i64().expect("a whole coordinate") as i32;
	SquarePos::new(at(0), at(1), at(2))
}

/// The area of every square a squares file lists.
fn area_of(rows: &[Value]) -> SquareArea {
	let squares: Vec<SquarePos> = rows.iter().map(coordinates).collect();
	let low = |f: fn(&SquarePos) -> i32| squares.iter().map(f).min().unwrap_or(0);
	let high = |f: fn(&SquarePos) -> i32| squares.iter().map(f).max().unwrap_or(-1) + 1;
	SquareArea::new((low(|s| s.x), low(|s| s.y)), (high(|s| s.x), high(|s| s.y)))
}

#[derive(Default)]
struct Tally {
	squares: usize,
	objects: usize,
	erosion_objects: usize,
	tile_overlays_in_front: usize,
	rooms: usize,
	differences: Vec<String>,
}

/// The world's text of an object: the shown sprite, then the attached sprites.
fn world_parts(world: &WorldMap, object: pz_world::ObjectRef<'_>) -> Vec<String> {
	std::iter::once(object.sprite())
		.chain(object.attached().iter().copied())
		.map(|id| world.tiles().name(id).to_owned())
		.collect()
}

fn compare_object(
	world: &WorldMap,
	at: SquarePos,
	index: usize,
	object: pz_world::ObjectRef<'_>,
	render_text: &str,
	plant_pictures_free: bool,
	tally: &mut Tally,
) {
	let ours = world_parts(world, object);
	let theirs: Vec<String> = render_text.split('+').map(str::to_owned).collect();
	tally.objects += 1;
	if object.flags().has(ObjectFlags::FROM_EROSION) {
		tally.erosion_objects += 1;
		if plant_pictures_free {
			return;
		}
	}
	if ours == theirs {
		return;
	}
	let overlay_in_front =
		theirs.len() == ours.len() + 1 && theirs[0] == ours[0] && theirs[2..] == ours[1..];
	if overlay_in_front {
		tally.tile_overlays_in_front += 1;
		return;
	}
	tally.differences.push(format!(
		"{at} object {index}: world {ours:?}, render {theirs:?}"
	));
}

fn compare_square(world: &WorldMap, row: &Value, plant_pictures_free: bool, tally: &mut Tally) {
	let at = coordinates(row);
	let render_text = row[3].as_str().expect("object text");
	let Some(square) = world.square(at) else {
		tally.differences.push(format!(
			"{at}: the render world lists the square, the world has none"
		));
		return;
	};
	tally.squares += 1;
	let render_objects: Vec<&str> = if square.object_count() == 0 && render_text.is_empty() {
		Vec::new()
	} else {
		render_text.split('|').collect()
	};
	if render_objects.len() != square.object_count() {
		tally.differences.push(format!(
			"{at}: {} objects in the world, {} in the render world",
			square.object_count(),
			render_objects.len()
		));
		return;
	}
	for (index, (object, text)) in square.objects().zip(render_objects).enumerate() {
		compare_object(world, at, index, object, text, plant_pictures_free, tally);
	}
}

/// The room id and the building rectangle the render world gave a square, against the world's.
fn compare_room_and_building(world: &WorldMap, cut_row: &Value, tally: &mut Tally) {
	let at = coordinates(cut_row);
	let render_room = cut_row[5].as_i64().expect("room id");
	let render_building: Vec<i64> = (6..10)
		.map(|i| cut_row[i].as_i64().expect("building"))
		.collect();
	let our_room = world.room_at(at).map_or(-1, |room| room.id);
	let our_building: Vec<i64> = world.building_at(at).map_or(vec![-1; 4], |id| {
		let b = world.building(id).bounds;
		[b.x, b.y, b.x2 - b.x, b.y2 - b.y].map(i64::from).to_vec()
	});
	tally.rooms += 1;
	if our_room != render_room || our_building != render_building {
		tally.differences.push(format!(
			"{at}: room {our_room} building {our_building:?}, render room {render_room} building {render_building:?}"
		));
	}
}

fn check_folder(install: &Path, gate: &Path, folder: &GateFolder, tally: &mut Tally) {
	// The gate was captured before placement existed: compare the plain map.
	let mut recipe = WorldRecipe::new(install, folder.erosion.clone());
	recipe.basements = BasementSource::Off;
	let mut world = WorldBuilder::build(recipe).expect("the world builds");
	let plant_pictures_free = PLANT_CYCLE_MONTHS.contains(&folder.start_month);
	for file in squares_files(&gate.join(&folder.name)) {
		let value = read_json(&file);
		let rows = value["squares"].as_array().expect("squares");
		world.ensure_area(area_of(rows));
		for row in rows {
			compare_square(&world, row, plant_pictures_free, tally);
		}
		for cut_row in value["cuts"].as_array().expect("cuts") {
			compare_room_and_building(&world, cut_row, tally);
		}
	}
}

#[test]
fn the_squares_of_the_world_equal_the_squares_the_render_world_listed() {
	let gate = gate_dir();
	let install = match oracle_install() {
		Ok(install) if gate.join(GATE_FILE).exists() => install,
		_ => {
			eprintln!(
				"skipped: no oracle install or no world gate capture at {}",
				gate.display()
			);
			return;
		}
	};
	let mut tally = Tally::default();
	for folder in gate_folders(&gate) {
		check_folder(&install, &gate, &folder, &mut tally);
	}
	eprintln!(
		"{} squares, {} objects ({} from erosion), {} tile overlays in front, {} rooms and buildings compared, {} differences",
		tally.squares,
		tally.objects,
		tally.erosion_objects,
		tally.tile_overlays_in_front,
		tally.rooms,
		tally.differences.len()
	);
	for line in tally.differences.iter().take(20) {
		eprintln!("DIFFERENCE {line}");
	}
	assert!(
		tally.differences.is_empty(),
		"{} differences",
		tally.differences.len()
	);
	assert!(
		tally.squares >= LEAST_SQUARES_COMPARED,
		"only {} squares compared",
		tally.squares
	);
}
