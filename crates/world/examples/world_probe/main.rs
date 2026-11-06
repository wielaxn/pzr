//! Measurement probe of `pz-world` (docs/design/world.md section 8): how long a chunk takes to make, how many objects carry
//! attached sprites, and what the first storage costs in memory.
//!
//! ```text
//! world_probe [--gate DIR] [--erosion on|off] [--basements on|off] [--sample gate|placements] [--seed TEXT]
//!             [--out FILE] [--install DIR]
//! ```
//!
//! Builds the world of the default recipe, then makes every chunk that the `*.squares.json` files under `--gate` (a capture of
//! `tools/parity/render_scene/world_gate.py`) touch, one chunk at a time, timing each. Without `--gate` it makes the chunks of
//! a 15 by 11 chunk block round the first house of the cut-away scenes. `--sample placements` makes instead every chunk that a
//! basement placement reaches (the chunks stamping writes into). `--basements off` builds the world without placement. Times
//! placement at world start apart (reading the definitions and stamps, drawing the placements) and the whole build. Writes one
//! JSON summary.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use pz_core::WorldSeed;
use pz_core::hash::sha256_hex;
use pz_entities::Entities;
use pz_probe_kit::counting_alloc::{self, CountingAllocator};
use pz_probe_kit::{config, files, options};
use pz_world::edit::{EditableWorld, ListPlace, WorldCommands, WorldEdit};
use pz_world::terrain::ObjectData;
use pz_world::{
	BasementPlan, BasementSource, ChunkPos, DoorState, ErosionSetup, LocalPos, ObjectFlags,
	ObjectState, Placement, SquareArea, SquarePos, WorldBuilder, WorldLoad, WorldMap, WorldRecipe,
	WorldView,
};
use serde_json::{Value, json};

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

const DEFAULT_OUTPUT: &str = ".local/engine/world_probe/chunks.json";
const GATE_FLAG: &str = "--gate";
const EROSION_FLAG: &str = "--erosion";
const BASEMENTS_FLAG: &str = "--basements";
const SAMPLE_FLAG: &str = "--sample";
const SEED_FLAG: &str = "--seed";
const MAP_SETTING: &str = "Muldraugh, KY";
/// A chunk block round the first house of the cut-away scenes (squares 10_680, 9_366), in chunks.
const DEFAULT_BLOCK: ((i32, i32), (i32, i32)) = ((1_329, 1_167), (1_343, 1_177));
const MILLIS_PER_SECOND: f64 = 1_000.0;
const NANOS_PER_SECOND: f64 = 1_000_000_000.0;
/// How many times the lookup and walk timings go over the whole sample; the median of the repeats is reported.
const TIMING_REPEATS: usize = 9;

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("world_probe: {message}");
			ExitCode::from(2)
		}
	}
}

fn run(args: &[String]) -> Result<(), String> {
	let flags = [
		GATE_FLAG,
		EROSION_FLAG,
		BASEMENTS_FLAG,
		SAMPLE_FLAG,
		SEED_FLAG,
	];
	let options = options::parse(args, DEFAULT_OUTPUT, &flags)?;
	let flag = |name: &str, off: &str| options.extra.get(name).is_none_or(|v| v != off);
	let (erosion_on, basements_on) = (flag(EROSION_FLAG, "off"), flag(BASEMENTS_FLAG, "off"));
	let root = config::repo_root();
	let mut setup = ErosionSetup::default_in(&root);
	if !erosion_on {
		setup.draw_table = PathBuf::from("/nonexistent/draw-table.bin");
	}
	let mut recipe = WorldRecipe::new(&options.install, setup);
	if let Some(seed) = options.extra.get(SEED_FLAG) {
		recipe.seed = WorldSeed::new(seed);
	}
	let (placement_seconds, placements) = time_placement(&options.install, recipe.seed.text())?;
	if !basements_on {
		recipe.basements = BasementSource::Off;
	}
	let opened = Instant::now();
	let mut world = WorldBuilder::build(recipe).map_err(|e| e.to_string())?;
	let open_seconds = opened.elapsed().as_secs_f64();
	let chunks = match options.extra.get(SAMPLE_FLAG).map(String::as_str) {
		Some("placements") => chunks_reached_by_placements(&placements),
		_ => match options.extra.get(GATE_FLAG) {
			Some(gate) => chunks_of_gate(Path::new(gate))?,
			None => default_block(),
		},
	};

	let before = counting_alloc::counts();
	counting_alloc::set_counting(true);
	let mut millis: Vec<f64> = Vec::with_capacity(chunks.len());
	for &(cx, cy) in &chunks {
		let started = Instant::now();
		world.ensure_area(SquareArea::new((cx * 8, cy * 8), (cx * 8 + 8, cy * 8 + 8)));
		millis.push(started.elapsed().as_secs_f64() * MILLIS_PER_SECOND);
	}
	counting_alloc::set_counting(false);
	let used = counting_alloc::counts().since(before);

	let mut summary = summarise(
		&world,
		&chunks,
		&millis,
		open_seconds,
		erosion_on,
		used.live_bytes,
	);
	summary["basements"] = json!(basements_on);
	summary["seed"] = json!(world.seed().text());
	summary["placements"] = json!(world.basements().placements().len());
	summary["placement_seconds"] = placement_seconds;
	summary["reading"] = time_reading(&world);
	summary["content_sha256"] = json!(content_checksum(&world));
	// Last: editing leaves the sample world changed.
	summary["editing"] = time_editing(&mut world);
	files::write_json_pretty(&options.output, &summary)?;
	println!(
		"{}",
		serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?
	);
	Ok(())
}

/// Placement at world start, timed in its two parts: reading the definitions, locations and stamps, then drawing. Gives the
/// placements too, so a sample can use them whether or not the world places them.
fn time_placement(install: &Path, seed_text: &str) -> Result<(Value, Vec<Placement>), String> {
	let started = Instant::now();
	let plan = BasementPlan::load(install, MAP_SETTING).map_err(|e| e.to_string())?;
	let read_seconds = started.elapsed().as_secs_f64();
	let started = Instant::now();
	let placements = plan.place(seed_text);
	let draw_seconds = started.elapsed().as_secs_f64();
	let timing = json!({
		"read_definitions_locations_and_stamps": read_seconds,
		"draw": draw_seconds,
		"locations": plan.location_count(),
		"placements": placements.len(),
	});
	Ok((timing, placements))
}

/// The chunks a placement's box, one square wider east and south, reaches (spec B8), in ascending (y, x).
fn chunks_reached_by_placements(placements: &[Placement]) -> Vec<ChunkPos> {
	let mut reached = BTreeSet::new();
	for p in placements {
		let (x_low, x_high) = (p.x.div_euclid(8), (p.x + p.width).div_euclid(8));
		let (y_low, y_high) = (p.y.div_euclid(8), (p.y + p.height).div_euclid(8));
		for y in y_low..=y_high {
			for x in x_low..=x_high {
				reached.insert((y, x));
			}
		}
	}
	reached.into_iter().map(|(y, x)| (x, y)).collect()
}

fn default_block() -> Vec<ChunkPos> {
	let ((x0, y0), (x1, y1)) = DEFAULT_BLOCK;
	(y0..y1)
		.flat_map(|y| (x0..x1).map(move |x| (x, y)))
		.collect()
}

/// The distinct chunks of the squares in every `*.squares.json` under a gate capture, in ascending (y, x).
fn chunks_of_gate(gate: &Path) -> Result<Vec<ChunkPos>, String> {
	let mut chunks = BTreeSet::new();
	for folder in std::fs::read_dir(gate).map_err(|e| format!("{}: {e}", gate.display()))? {
		let folder = folder.map_err(|e| e.to_string())?.path();
		if !folder.is_dir() {
			continue;
		}
		for file in std::fs::read_dir(&folder).map_err(|e| e.to_string())? {
			let path = file.map_err(|e| e.to_string())?.path();
			if path.to_string_lossy().ends_with(".squares.json") {
				add_chunks_of_squares_file(&path, &mut chunks)?;
			}
		}
	}
	Ok(chunks.into_iter().map(|(y, x)| (x, y)).collect())
}

fn add_chunks_of_squares_file(
	path: &Path,
	chunks: &mut BTreeSet<(i32, i32)>,
) -> Result<(), String> {
	let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
	let value: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
	for row in value["squares"].as_array().into_iter().flatten() {
		let coordinate = |i: usize| row[i].as_i64().map(|v| v as i32);
		if let (Some(x), Some(y)) = (coordinate(0), coordinate(1)) {
			chunks.insert((y.div_euclid(8), x.div_euclid(8)));
		}
	}
	Ok(())
}

fn percentile(sorted: &[f64], fraction: f64) -> f64 {
	let index = ((sorted.len() - 1) as f64 * fraction).round() as usize;
	sorted[index]
}

fn summarise(
	world: &dyn WorldView,
	chunks: &[ChunkPos],
	millis: &[f64],
	open_seconds: f64,
	erosion_on: bool,
	live_bytes: i64,
) -> Value {
	let (mut squares, mut objects, mut with_attached, mut attached_sprites) =
		(0usize, 0usize, 0usize, 0usize);
	let (mut eroded, mut eroded_with_attached, mut special) = (0usize, 0usize, 0usize);
	for chunk in world.loaded_chunks() {
		for z in chunk.levels() {
			for square in chunk.squares(z) {
				squares += 1;
				for object in square.objects() {
					objects += 1;
					let attached = object.attached().len();
					with_attached += usize::from(attached > 0);
					attached_sprites += attached;
					let from_erosion = object.flags().has(ObjectFlags::FROM_EROSION);
					eroded += usize::from(from_erosion);
					eroded_with_attached += usize::from(from_erosion && attached > 0);
					special += usize::from(object.flags().has(ObjectFlags::SPECIAL));
				}
			}
		}
	}
	let table_bytes: usize = world.loaded_chunks().map(|chunk| chunk.table_bytes()).sum();
	let map_objects = objects - eroded;
	let map_with_attached = with_attached - eroded_with_attached;
	let mut sorted = millis.to_vec();
	sorted.sort_by(f64::total_cmp);
	let total: f64 = millis.iter().sum();
	json!({
		"erosion": erosion_on,
		"world_open_seconds": open_seconds,
		"chunks": chunks.len(),
		"chunk_total_ms": total,
		"chunk_mean_ms": total / millis.len() as f64,
		"chunk_median_ms": percentile(&sorted, 0.5),
		"chunk_p95_ms": percentile(&sorted, 0.95),
		"chunk_max_ms": percentile(&sorted, 1.0),
		"squares": squares,
		"objects": objects,
		"objects_from_map": map_objects,
		"objects_from_erosion": eroded,
		"special_objects": special,
		"objects_with_attached": with_attached,
		"objects_with_attached_share": with_attached as f64 / objects as f64,
		"map_objects_with_attached": map_with_attached,
		"map_objects_with_attached_share": map_with_attached as f64 / map_objects as f64,
		"attached_sprites": attached_sprites,
		"live_bytes_after_making": live_bytes,
		"live_bytes_per_object": live_bytes as f64 / objects as f64,
		"chunk_table_bytes": table_bytes,
		"chunk_table_bytes_per_object": table_bytes as f64 / objects as f64,
	})
}

/// Every square of the loaded chunks, as the world lists them (ascending chunk, then level, then row by row).
fn all_squares(world: &dyn WorldView) -> Vec<SquarePos> {
	world
		.loaded_chunks()
		.flat_map(|chunk| {
			chunk
				.levels()
				.flat_map(move |z| chunk.squares(z).map(|square| square.pos()))
		})
		.collect()
}

fn median(mut repeats: Vec<f64>) -> f64 {
	repeats.sort_by(f64::total_cmp);
	repeats[repeats.len() / 2]
}

/// Times reading: a lookup of every square of the sample through the trait object (chunk table, then slab), and a walk over
/// the objects of every square. Nanoseconds per square and per object, median of the repeats; the machine is shared, so these
/// are ceilings.
fn time_reading(world: &dyn WorldView) -> Value {
	let positions = all_squares(world);
	let lookup = |world: &dyn WorldView| {
		let started = Instant::now();
		let mut seen = 0usize;
		for &pos in &positions {
			seen += world.square(pos).map_or(0, |square| square.object_count());
		}
		std::hint::black_box(seen);
		started.elapsed().as_secs_f64()
	};
	let walk = |world: &dyn WorldView| {
		let started = Instant::now();
		let mut sum = 0u64;
		for &pos in &positions {
			let Some(square) = world.square(pos) else {
				continue;
			};
			for object in square.objects() {
				sum += u64::from(object.sprite().0) + object.attached().len() as u64;
			}
		}
		std::hint::black_box(sum);
		started.elapsed().as_secs_f64()
	};
	let lookups = median((0..TIMING_REPEATS).map(|_| lookup(world)).collect());
	let walks = median((0..TIMING_REPEATS).map(|_| walk(world)).collect());
	let objects: usize = positions
		.iter()
		.filter_map(|&pos| world.square(pos))
		.map(|square| square.object_count())
		.sum();
	json!({
		"squares": positions.len(),
		"lookup_ns_per_square": lookups * NANOS_PER_SECOND / positions.len() as f64,
		"lookup_and_walk_ns_per_object": walks * NANOS_PER_SECOND / objects as f64,
	})
}

/// A hash of everything the sample world says about its squares, in reading order: position, flags, room, and for each object
/// its sprite, kind, flags and attached sprites. Two storages that agree on this hash hold the same world.
fn content_checksum(world: &dyn WorldView) -> String {
	let mut bytes: Vec<u8> = Vec::new();
	let mut put = |value: i64| bytes.extend_from_slice(&value.to_le_bytes());
	for chunk in world.loaded_chunks() {
		put(i64::from(chunk.pos().0));
		put(i64::from(chunk.pos().1));
		put(i64::from(*chunk.levels().start()));
		put(i64::from(*chunk.levels().end()));
		for z in chunk.levels() {
			for square in chunk.squares(z) {
				put(i64::from(square.pos().x));
				put(i64::from(square.pos().y));
				put(i64::from(square.pos().z));
				put(i64::from(square.flags().bits()));
				put(square.room().map_or(i64::MIN, |room| room.0));
				put(square.object_count() as i64);
				for object in square.objects() {
					put(i64::from(object.sprite().0));
					put(object.kind() as i64);
					put(i64::from(object.flags().has(ObjectFlags::SPECIAL)));
					put(i64::from(object.flags().has(ObjectFlags::FROM_EROSION)));
					put(object.attached().len() as i64);
					for sprite in object.attached() {
						put(i64::from(sprite.0));
					}
				}
			}
		}
		let sky_open = (0..64u8).fold(0u64, |mask, i| {
			let local = LocalPos::new(i % 8, i / 8).expect("inside the chunk");
			mask | u64::from(chunk.sky_open(local)) << i
		});
		put(sky_open as i64);
	}
	sha256_hex(&bytes)
}

/// How many squares the editing timings use.
const EDIT_SAMPLE_SQUARES: usize = 2_000;

/// Times edits on the loaded sample: an object put at the end of a square and taken out again (reported per edit), the promotion of
/// the first object of a square, the setting of its state, and the same placing and removing recorded in a `WorldCommands` and
/// applied. Nanoseconds per edit; the machine is shared, so these are ceilings.
fn time_editing(world: &mut WorldMap) -> Value {
	let squares: Vec<SquarePos> = all_squares(world)
		.into_iter()
		.filter(|&pos| {
			world
				.square(pos)
				.is_some_and(|square| square.object_count() > 0)
		})
		.take(EDIT_SAMPLE_SQUARES)
		.collect();
	let first_object = |world: &WorldMap, pos: SquarePos| {
		world
			.square(pos)
			.and_then(|square| square.object(0))
			.map(|object| ObjectData {
				sprite: object.sprite(),
				kind: object.kind(),
				flags: object.flags(),
				attached: object.attached().into(),
			})
	};
	let objects: Vec<ObjectData> = squares
		.iter()
		.map(|&pos| first_object(world, pos).expect("a square with an object"))
		.collect();
	let mut entities = Entities::new();
	let per_edit = |seconds: f64, edits: usize| seconds * NANOS_PER_SECOND / edits as f64;

	// The first pass moves each list out of the exact room the bulk load gave it; the second reuses the rooms left behind.
	let mut place_and_remove = || {
		let started = Instant::now();
		let mut editor = world.editor(&mut entities);
		for (&pos, object) in squares.iter().zip(&objects) {
			let index = editor
				.place_object(pos, ListPlace::End, object)
				.expect("loaded");
			editor.remove_object(pos, index).expect("just placed");
		}
		per_edit(started.elapsed().as_secs_f64(), 2 * squares.len())
	};
	let first_touch = place_and_remove();
	let steady = median((0..TIMING_REPEATS).map(|_| place_and_remove()).collect());

	let mut commands = WorldCommands::new();
	for (&pos, object) in squares.iter().zip(&objects) {
		commands.record(WorldEdit::PlaceObject {
			pos,
			at: ListPlace::End,
			object: object.clone(),
		});
	}
	let recorded = Instant::now();
	let count = commands.len();
	let applied = world.apply(&mut commands, &mut entities);
	let apply = per_edit(recorded.elapsed().as_secs_f64(), count);
	assert_eq!(applied.applied, count);
	let mut cleanup = WorldCommands::new();
	for &pos in &squares {
		let last = world.square(pos).map_or(0, |square| square.object_count()) - 1;
		cleanup.record(WorldEdit::RemoveObject { pos, index: last });
	}
	world.apply(&mut cleanup, &mut entities);

	let started = Instant::now();
	let mut editor = world.editor(&mut entities);
	for &pos in &squares {
		editor.promote(pos, 0).expect("the first object");
	}
	let promote = per_edit(started.elapsed().as_secs_f64(), squares.len());

	let started = Instant::now();
	let mut editor = world.editor(&mut entities);
	for &pos in &squares {
		editor
			.set_object_state(pos, 0, ObjectState::Door(DoorState::unlocked(true)))
			.expect("promoted");
	}
	let set_state = per_edit(started.elapsed().as_secs_f64(), squares.len());
	json!({
		"squares": squares.len(),
		"place_or_remove_first_touch_ns": first_touch,
		"place_or_remove_steady_ns": steady,
		"place_through_commands_ns": apply,
		"promote_ns": promote,
		"set_state_ns": set_state,
		"dirty_chunks": world.loaded_chunks().filter(|chunk| chunk.is_dirty()).count(),
	})
}
