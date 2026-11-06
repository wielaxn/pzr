//! Benchmark of the `pz-entities` facade: spawn, query, lookup and dirty-mark costs at 100,000 and 1,000,000
//! entities, and the loaded-area case (50,000 squares with about 3 objects each, packed records against
//! entities) that the later `pz-world` decision needs.
//!
//!     cargo run --release -p pz-entities --example entities_bench            # everything
//!     cargo run --release -p pz-entities --example entities_bench -- core    # spawn, query, lookup, dirty only
//!     cargo run --release -p pz-entities --example entities_bench -- loaded  # loaded-area case only
//!     cargo run --release -p pz-entities --example entities_bench -- edits   # edit-rate and big-base cases only
//!
//! The edit-rate case (`entities_bench/edit_*.rs`, `big_base.rs`) compares layouts for the packed store's per-square
//! object lists; its counting allocator is `pz_probe_kit::counting_alloc`. Pin it to one core for a clean run:
//! `taskset -c 3 cargo run ...`.
//!
//! Every number is the median of several repeats, with min and max. All data is invented. The loaded-area case
//! runs each variant in a fresh child process so that memory use is read from an empty heap.

// Components carry fields only to give them a realistic size; the benchmark never reads most of them.
#![allow(dead_code)]

use std::hint::black_box;
use std::process::Command;
use std::thread;
use std::time::Instant;

#[path = "entities_bench/big_base.rs"]
mod big_base;
#[path = "entities_bench/edit_layouts.rs"]
mod edit_layouts;
#[path = "entities_bench/edit_rate.rs"]
mod edit_rate;

use pz_core::WorldRng;
use pz_entities::{
	Commands, DirtySets, Entities, EntityId, GroundItemKind, Handle, VehicleKind, WorkerMarks,
	WorldObjectKind, ZombieKind,
};
use pz_probe_kit::counting_alloc::CountingAllocator;

/// Counts allocations while the edit-rate case switches counting on; otherwise a plain pass-through.
#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

const SMALL_WORLD: usize = 100_000;
const LARGE_WORLD: usize = 1_000_000;
const REPEATS_SMALL: usize = 21;
const REPEATS_LARGE: usize = 15;
/// Share of the world that is a zombie; the rest is vehicles and ground items.
const ZOMBIE_PER_16: usize = 14;
/// One zombie in this many carries the `Crawling` tag, which gives the store a second zombie layout.
const CRAWLING_EVERY: usize = 16;
/// Entities marked dirty in the partial-marking case: one in this many.
const DIRTY_ONE_IN: usize = 20;
const LOOKUPS: usize = 100_000;
const WORKER_THREADS: usize = 4;
const SEED: u64 = 20_261_103;

const LOADED_SQUARES: usize = 50_000;
const LOADED_MAX_OBJECTS_PER_SQUARE: u64 = 5;
const LOADED_SCAN_REPEATS: usize = 7;
const LOADED_PROCESS_REPEATS: usize = 9;
const RANDOM_SQUARE_READS: usize = 20_000;

#[derive(Clone, Copy)]
struct Position {
	x: f32,
	y: f32,
	z: f32,
}

#[derive(Clone, Copy)]
struct Velocity {
	dx: f32,
	dy: f32,
}

#[derive(Clone, Copy)]
struct Health(i32);

#[derive(Clone, Copy)]
struct Mood(u8);

#[derive(Clone, Copy)]
struct Target(Option<EntityId>);

#[derive(Clone, Copy)]
struct Seats([Option<EntityId>; 4]);

#[derive(Clone, Copy)]
struct ItemStack {
	item_type: u32,
	count: u16,
}

#[derive(Default)]
struct Crawling;

/// A mixed world of zombies (two layouts), vehicles and ground items. Returns the store and every handle.
fn build_world(size: usize) -> (Entities, Vec<Handle>) {
	let mut entities = Entities::new();
	let handles = (0..size).map(|n| spawn_mixed(&mut entities, n)).collect();
	(entities, handles)
}

fn spawn_mixed(entities: &mut Entities, n: usize) -> Handle {
	let position = Position {
		x: n as f32,
		y: (n % 1000) as f32,
		z: 0.0,
	};
	match n % 16 {
		slot if slot < ZOMBIE_PER_16 => {
			let zombie = entities.spawn::<ZombieKind, _>((
				position,
				Velocity { dx: 0.1, dy: -0.1 },
				Health(100),
				Mood(0),
				Target(None),
			));
			if n.is_multiple_of(CRAWLING_EVERY) {
				entities
					.add_tag::<Crawling>(entities.resolve(zombie).expect("just spawned"))
					.expect("just spawned");
			}
			zombie
		}
		14 => entities.spawn::<VehicleKind, _>((position, Seats([None; 4]), Health(500))),
		_ => entities.spawn::<GroundItemKind, _>((
			position,
			ItemStack {
				item_type: n as u32,
				count: 1,
			},
		)),
	}
}

// ---------------------------------------------------------------------------------------------------------------
// Statistics and timing

struct Stats {
	median: f64,
	min: f64,
	max: f64,
}

fn stats(mut samples: Vec<f64>) -> Stats {
	samples.sort_by(f64::total_cmp);
	Stats {
		median: samples[samples.len() / 2],
		min: samples[0],
		max: samples[samples.len() - 1],
	}
}

fn seconds(work: impl FnOnce()) -> f64 {
	let start = Instant::now();
	work();
	start.elapsed().as_secs_f64()
}

/// Runs `measure` (which returns nanoseconds per item) `repeats` times, after one untimed warm-up.
fn repeat_ns(repeats: usize, mut measure: impl FnMut() -> f64) -> Stats {
	measure();
	stats((0..repeats).map(|_| measure()).collect())
}

fn print_row(label: &str, per: &str, s: &Stats) {
	println!(
		"| {label:<46} | {:>9.2} | {:>9.2} | {:>9.2} | {per} |",
		s.median, s.min, s.max
	);
}

fn print_header(title: &str) {
	println!("\n### {title}\n");
	println!("| case | median | min | max | unit |");
	println!("|---|---:|---:|---:|---|");
}

fn ns_per(count: usize, seconds: f64) -> f64 {
	seconds * 1e9 / count as f64
}

// ---------------------------------------------------------------------------------------------------------------
// Core operations

fn bench_core(size: usize, repeats: usize) {
	print_header(&format!(
		"{size} entities, {repeats} repeats (after 1 warm-up)"
	));
	bench_spawn_and_despawn(size, repeats);
	bench_small_apply(size, repeats);
	bench_queries(size, repeats);
	bench_lookups(size, repeats);
	bench_dirty_marks(size, repeats);
}

fn bench_spawn_and_despawn(size: usize, repeats: usize) {
	let direct = repeat_ns(repeats, || {
		let mut entities = Entities::new();
		let elapsed = seconds(|| {
			for n in 0..size {
				black_box(spawn_mixed(&mut entities, n));
			}
		});
		black_box(entities.len());
		ns_per(size, elapsed)
	});
	print_row(
		"spawn, direct (mixed, 2 zombie layouts)",
		"ns / entity",
		&direct,
	);

	let deferred = repeat_ns(repeats, || {
		let mut entities = Entities::new();
		let mut commands = Commands::new();
		let elapsed = seconds(|| {
			for n in 0..size {
				record_spawn(&mut commands, n);
			}
			entities.apply(&mut commands);
		});
		black_box(entities.len());
		ns_per(size, elapsed)
	});
	print_row(
		"spawn, deferred (record + apply, no tag)",
		"ns / entity",
		&deferred,
	);

	let despawn = repeat_ns(repeats, || {
		let (mut entities, handles) = build_world(size);
		let elapsed = seconds(|| {
			for handle in &handles {
				entities.despawn_handle(*handle).expect("alive");
			}
		});
		black_box(entities.len());
		ns_per(size, elapsed)
	});
	print_row("despawn, direct", "ns / entity", &despawn);
}

/// The cost of a phase boundary that applies a few deferred spawns to a big world: after the spawns, the store
/// gives the new entities their place in the handle directory.
fn bench_small_apply(size: usize, repeats: usize) {
	const SPAWNS_PER_BOUNDARY: usize = 10;
	let (mut entities, _) = build_world(size);
	let mut commands = Commands::new();
	let apply = repeat_ns(repeats, || {
		for n in 0..SPAWNS_PER_BOUNDARY {
			record_spawn(&mut commands, n);
		}
		let elapsed = seconds(|| entities.apply(&mut commands));
		elapsed * 1e9
	});
	print_row(
		"apply 10 deferred spawns to this world",
		"ns / boundary",
		&apply,
	);
}

fn record_spawn(commands: &mut Commands, n: usize) {
	let position = Position {
		x: n as f32,
		y: 0.0,
		z: 0.0,
	};
	match n % 16 {
		slot if slot < ZOMBIE_PER_16 => commands.spawn::<ZombieKind, _>((
			position,
			Velocity { dx: 0.1, dy: -0.1 },
			Health(100),
			Mood(0),
			Target(None),
		)),
		14 => commands.spawn::<VehicleKind, _>((position, Seats([None; 4]), Health(500))),
		_ => commands.spawn::<GroundItemKind, _>((
			position,
			ItemStack {
				item_type: 0,
				count: 1,
			},
		)),
	}
}

fn bench_queries(size: usize, repeats: usize) {
	let (mut entities, _) = build_world(size);
	let zombies = entities.ids_of_kind::<ZombieKind>().len();

	let moving = repeat_ns(repeats, || {
		let elapsed = seconds(|| {
			for (position, velocity) in entities.query_mut::<(&mut Position, &Velocity)>() {
				position.x += velocity.dx;
				position.y += velocity.dy;
			}
		});
		ns_per(zombies, elapsed)
	});
	print_row(
		"query_mut (&mut Position, &Velocity)",
		"ns / matching entity",
		&moving,
	);

	let reading = repeat_ns(repeats, || {
		let mut total = 0.0f32;
		let elapsed = seconds(|| {
			for (position, health) in entities.query::<(&Position, &Health)>().iter() {
				total += position.x + health.0 as f32;
			}
		});
		black_box(total);
		ns_per(size, elapsed)
	});
	print_row(
		"query (&Position, &Health), shared",
		"ns / matching entity",
		&reading,
	);

	let by_kind = repeat_ns(repeats, || {
		let elapsed = seconds(|| {
			black_box(entities.ids_of_kind::<ZombieKind>());
		});
		ns_per(zombies, elapsed)
	});
	print_row(
		"ids_of_kind::<ZombieKind>() into a Vec",
		"ns / matching entity",
		&by_kind,
	);

	let crawling_count = entities
		.query::<pz_entities::With<&Position, &Crawling>>()
		.iter()
		.map(|_| 1)
		.sum::<usize>();
	let tagged = repeat_ns(repeats, || {
		let mut total = 0.0f32;
		let elapsed = seconds(|| {
			for position in entities
				.query::<pz_entities::With<&Position, &Crawling>>()
				.iter()
			{
				total += position.x;
			}
		});
		black_box(total);
		ns_per(crawling_count, elapsed)
	});
	print_row(
		"query With<&Position, &Crawling> (tag filter)",
		"ns / matching entity",
		&tagged,
	);
}

fn bench_lookups(size: usize, repeats: usize) {
	let (mut entities, handles) = build_world(size);
	let mut rng = WorldRng::from_seed(SEED);
	let picks: Vec<Handle> = (0..LOOKUPS)
		.map(|_| handles[rng.below(handles.len() as u64) as usize])
		.collect();

	let resolve = repeat_ns(repeats, || {
		let elapsed = seconds(|| {
			for handle in &picks {
				black_box(entities.resolve(*handle).is_ok());
			}
		});
		ns_per(LOOKUPS, elapsed)
	});
	print_row("resolve(handle), random order", "ns / lookup", &resolve);

	let picked_ids: Vec<EntityId> = picks
		.iter()
		.map(|handle| entities.resolve(*handle).expect("alive"))
		.collect();
	let get_mut = repeat_ns(repeats, || {
		let elapsed = seconds(|| {
			for id in &picked_ids {
				if let Ok(position) = entities.get_mut::<Position>(*id) {
					position.z += 1.0;
				}
			}
		});
		ns_per(LOOKUPS, elapsed)
	});
	print_row(
		"get_mut::<Position>(id), random order",
		"ns / lookup",
		&get_mut,
	);

	let resolved_get_mut = repeat_ns(repeats, || {
		let elapsed = seconds(|| {
			for handle in &picks {
				if let Ok(id) = entities.resolve(*handle)
					&& let Ok(position) = entities.get_mut::<Position>(id)
				{
					position.z += 1.0;
				}
			}
		});
		ns_per(LOOKUPS, elapsed)
	});
	print_row(
		"resolve + get_mut (the Lua call path)",
		"ns / lookup",
		&resolved_get_mut,
	);
}

fn bench_dirty_marks(size: usize, repeats: usize) {
	let (entities, handles) = build_world(size);
	let some: Vec<Handle> = handles.iter().copied().step_by(DIRTY_ONE_IN).collect();

	let mark_some = repeat_ns(repeats, || {
		let mut dirty = DirtySets::new();
		let elapsed = seconds(|| {
			for handle in &some {
				dirty.mark(*handle);
			}
		});
		black_box(dirty);
		ns_per(some.len(), elapsed)
	});
	print_row(
		"DirtySets::mark, 5% of entities, first mark",
		"ns / mark",
		&mark_some,
	);

	let mark_twice = repeat_ns(repeats, || {
		let mut dirty = DirtySets::new();
		for handle in &some {
			dirty.mark(*handle);
		}
		let elapsed = seconds(|| {
			for handle in &some {
				dirty.mark(*handle);
			}
		});
		black_box(dirty);
		ns_per(some.len(), elapsed)
	});
	print_row(
		"DirtySets::mark, repeat mark (deduplicated)",
		"ns / mark",
		&mark_twice,
	);

	let drain = repeat_ns(repeats, || {
		let mut dirty = DirtySets::new();
		for handle in &handles {
			dirty.mark(*handle);
		}
		let elapsed = seconds(|| {
			for kind in pz_entities::EntityKind::ALL {
				black_box(dirty.take_live(kind, &entities));
			}
		});
		ns_per(handles.len(), elapsed)
	});
	print_row("take_live, every entity marked", "ns / entry", &drain);

	let merge = repeat_ns(repeats, || {
		let mut workers: Vec<WorkerMarks> =
			(0..WORKER_THREADS).map(|_| WorkerMarks::new()).collect();
		let marked = thread::scope(|scope| {
			for (index, marks) in workers.iter_mut().enumerate() {
				let handles = &handles;
				scope.spawn(move || {
					for handle in handles.iter().skip(index).step_by(WORKER_THREADS) {
						marks.mark(*handle);
					}
				});
			}
			handles.len()
		});
		let mut dirty = DirtySets::new();
		let elapsed = seconds(|| dirty.merge_worker_marks(&mut workers));
		black_box(dirty);
		ns_per(marked, elapsed)
	});
	print_row(
		"merge_worker_marks (join step), every entity",
		"ns / mark",
		&merge,
	);
}

// ---------------------------------------------------------------------------------------------------------------
// Loaded-area case: 50,000 squares, about 3 objects each

/// A simple built piece kept in a compact record: sprite plus a few bytes of inert state.
#[derive(Clone, Copy)]
struct PackedObject {
	sprite: u32,
	health: u16,
	material: u8,
	owner: u8,
}

#[derive(Clone, Copy)]
struct SquarePosition {
	x: i32,
	y: i32,
	z: i32,
}

#[derive(Clone, Copy)]
struct Sprite(u32);

#[derive(Clone, Copy)]
struct ObjectState {
	health: u16,
	material: u8,
	owner: u8,
}

/// The objects per square, in order, stored flat: `starts[s]..starts[s + 1]` is the range of square `s`.
struct SquareLists<T> {
	starts: Vec<u32>,
	items: Vec<T>,
}

impl<T> SquareLists<T> {
	fn objects_of(&self, square: usize) -> &[T] {
		&self.items[self.starts[square] as usize..self.starts[square + 1] as usize]
	}
}

fn objects_on_each_square() -> Vec<u8> {
	let mut rng = WorldRng::from_seed(SEED);
	(0..LOADED_SQUARES)
		.map(|_| 1 + rng.below(LOADED_MAX_OBJECTS_PER_SQUARE) as u8)
		.collect()
}

fn object_of(square: usize, index_on_square: usize) -> PackedObject {
	PackedObject {
		sprite: (square * 7 + index_on_square) as u32,
		health: 100 + index_on_square as u16,
		material: (index_on_square % 4) as u8,
		owner: 0,
	}
}

fn packed_squares(counts: &[u8]) -> SquareLists<PackedObject> {
	let mut lists = SquareLists {
		starts: vec![0],
		items: Vec::new(),
	};
	for (square, &count) in counts.iter().enumerate() {
		lists
			.items
			.extend((0..count as usize).map(|i| object_of(square, i)));
		lists.starts.push(lists.items.len() as u32);
	}
	lists
}

fn entity_squares(counts: &[u8], entities: &mut Entities) -> SquareLists<EntityId> {
	let mut lists = SquareLists {
		starts: vec![0],
		items: Vec::new(),
	};
	for (square, &count) in counts.iter().enumerate() {
		for i in 0..count as usize {
			let object = object_of(square, i);
			let position = SquarePosition {
				x: (square % 250) as i32,
				y: (square / 250) as i32,
				z: 0,
			};
			let spawned = entities.spawn::<WorldObjectKind, _>((
				position,
				Sprite(object.sprite),
				ObjectState {
					health: object.health,
					material: object.material,
					owner: object.owner,
				},
			));
			lists
				.items
				.push(entities.resolve(spawned).expect("just spawned"));
		}
		lists.starts.push(lists.items.len() as u32);
	}
	lists
}

/// Resident memory of this process in kilobytes, from `/proc/self/status`.
fn resident_kib() -> u64 {
	let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
	status
		.lines()
		.find_map(|line| line.strip_prefix("VmRSS:"))
		.and_then(|rest| rest.split_whitespace().next())
		.and_then(|number| number.parse().ok())
		.unwrap_or(0)
}

fn pick_squares(rng: &mut WorldRng) -> Vec<usize> {
	(0..RANDOM_SQUARE_READS)
		.map(|_| rng.below(LOADED_SQUARES as u64) as usize)
		.collect()
}

/// One loaded-area variant in this process; prints `key=value` lines for the parent to collect.
fn loaded_child(variant: &str) {
	let counts = objects_on_each_square();
	let total: usize = counts.iter().map(|&c| usize::from(c)).sum();
	let mut rng = WorldRng::from_seed(SEED + 1);
	let picks = pick_squares(&mut rng);
	let before = resident_kib();
	let started = Instant::now();
	let (build_ms, memory_kib, scan_list, scan_query, random_read, picked_objects);
	match variant {
		"packed" => {
			let lists = packed_squares(&counts);
			build_ms = started.elapsed().as_secs_f64() * 1e3;
			memory_kib = resident_kib().saturating_sub(before);
			scan_list = median_of(LOADED_SCAN_REPEATS, || scan_packed(&lists), total);
			scan_query = f64::NAN;
			let (ns, objects) = random_packed(&lists, &picks);
			random_read = ns;
			picked_objects = objects;
		}
		_ => {
			let mut entities = Entities::new();
			let lists = entity_squares(&counts, &mut entities);
			build_ms = started.elapsed().as_secs_f64() * 1e3;
			memory_kib = resident_kib().saturating_sub(before);
			scan_list = median_of(
				LOADED_SCAN_REPEATS,
				|| scan_entities_by_list(&entities, &lists),
				total,
			);
			scan_query = median_of(
				LOADED_SCAN_REPEATS,
				|| scan_entities_by_query(&mut entities),
				total,
			);
			let (ns, objects) = random_entities(&entities, &lists, &picks);
			random_read = ns;
			picked_objects = objects;
		}
	}
	println!("objects={total}");
	println!("build_ms={build_ms}");
	println!("memory_kib={memory_kib}");
	println!("scan_list_ns={scan_list}");
	println!("scan_query_ns={scan_query}");
	println!("random_read_ns={random_read}");
	println!("random_objects={picked_objects}");
}

/// The median over repeats of a scan that returns elapsed seconds, as nanoseconds per object.
fn median_of(repeats: usize, mut scan: impl FnMut() -> f64, objects: usize) -> f64 {
	scan();
	let samples = (0..repeats).map(|_| ns_per(objects, scan())).collect();
	stats(samples).median
}

fn scan_packed(lists: &SquareLists<PackedObject>) -> f64 {
	let mut total = 0u64;
	let elapsed = seconds(|| {
		for square in 0..LOADED_SQUARES {
			for object in lists.objects_of(square) {
				total += u64::from(object.sprite) + u64::from(object.health);
			}
		}
	});
	black_box(total);
	elapsed
}

fn scan_entities_by_list(entities: &Entities, lists: &SquareLists<EntityId>) -> f64 {
	let mut total = 0u64;
	let elapsed = seconds(|| {
		for square in 0..LOADED_SQUARES {
			for id in lists.objects_of(square) {
				let sprite = entities.get::<Sprite>(*id).expect("object is alive");
				let state = entities.get::<ObjectState>(*id).expect("object is alive");
				total += u64::from(sprite.0) + u64::from(state.health);
			}
		}
	});
	black_box(total);
	elapsed
}

fn scan_entities_by_query(entities: &mut Entities) -> f64 {
	let mut total = 0u64;
	let elapsed = seconds(|| {
		for (sprite, state) in entities.query_mut::<(&Sprite, &ObjectState)>() {
			total += u64::from(sprite.0) + u64::from(state.health);
		}
	});
	black_box(total);
	elapsed
}

fn random_packed(lists: &SquareLists<PackedObject>, picks: &[usize]) -> (f64, usize) {
	let mut total = 0u64;
	let mut objects = 0;
	let elapsed = seconds(|| {
		for &square in picks {
			for object in lists.objects_of(square) {
				total += u64::from(object.sprite);
				objects += 1;
			}
		}
	});
	black_box(total);
	(ns_per(objects, elapsed), objects)
}

fn random_entities(
	entities: &Entities,
	lists: &SquareLists<EntityId>,
	picks: &[usize],
) -> (f64, usize) {
	let mut total = 0u64;
	let mut objects = 0;
	let elapsed = seconds(|| {
		for &square in picks {
			for id in lists.objects_of(square) {
				total += u64::from(entities.get::<Sprite>(*id).expect("object is alive").0);
				objects += 1;
			}
		}
	});
	black_box(total);
	(ns_per(objects, elapsed), objects)
}

fn run_loaded_child(variant: &str) -> Vec<(String, f64)> {
	let exe = std::env::current_exe().expect("own path");
	let output = Command::new(exe)
		.args(["loaded-child", variant])
		.output()
		.expect("child runs");
	String::from_utf8_lossy(&output.stdout)
		.lines()
		.filter_map(|line| line.split_once('='))
		.map(|(key, value)| (key.to_owned(), value.parse().unwrap_or(f64::NAN)))
		.collect()
}

fn collect(runs: &[Vec<(String, f64)>], key: &str) -> Stats {
	let samples = runs
		.iter()
		.filter_map(|run| run.iter().find(|(k, _)| k == key).map(|(_, v)| *v))
		.collect();
	stats(samples)
}

fn bench_loaded() {
	println!(
		"\n### Loaded area: {LOADED_SQUARES} squares, 1 to {LOADED_MAX_OBJECTS_PER_SQUARE} objects each (mean 3), {LOADED_PROCESS_REPEATS} fresh processes per variant\n"
	);
	println!(
		"| variant | objects | build ms (median/min/max) | memory bytes / object | scan by square list ns / object | scan by query ns / object | random square read ns / object |"
	);
	println!("|---|---:|---|---:|---:|---:|---:|");
	for variant in ["packed", "entity"] {
		let runs: Vec<_> = (0..LOADED_PROCESS_REPEATS)
			.map(|_| run_loaded_child(variant))
			.collect();
		let build = collect(&runs, "build_ms");
		let objects = collect(&runs, "objects").median;
		let memory = collect(&runs, "memory_kib");
		let scan_list = collect(&runs, "scan_list_ns");
		let scan_query = collect(&runs, "scan_query_ns");
		let random = collect(&runs, "random_read_ns");
		println!(
			"| {variant} | {objects:.0} | {:.1} / {:.1} / {:.1} | {:.1} ({:.1} to {:.1}) | {:.2} | {:.2} | {:.2} |",
			build.median,
			build.min,
			build.max,
			memory.median * 1024.0 / objects,
			memory.min * 1024.0 / objects,
			memory.max * 1024.0 / objects,
			scan_list.median,
			scan_query.median,
			random.median,
		);
	}
	println!(
		"\nmemory is the growth of resident memory around the build, so it includes the square lists and allocator overhead"
	);
}

// ---------------------------------------------------------------------------------------------------------------
// Conditions

fn read_first_line(path: &str) -> String {
	std::fs::read_to_string(path)
		.map(|text| text.lines().next().unwrap_or("").trim().to_owned())
		.unwrap_or_else(|_| "unknown".to_owned())
}

fn game_server_processes() -> String {
	let output = Command::new("pgrep")
		.args(["-fc", "zombie/network/Game[S]erver"])
		.output();
	output
		.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
		.unwrap_or_else(|_| "unknown".to_owned())
}

fn print_conditions(moment: &str) {
	println!(
		"conditions {moment}: load average (1, 5, 15 min) {}; game server processes {}; cpu governor {}",
		read_first_line("/proc/loadavg"),
		game_server_processes(),
		read_first_line("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"),
	);
}

fn main() {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match args.first().map(String::as_str) {
		Some("loaded-child") => loaded_child(args.get(1).map_or("entity", String::as_str)),
		Some("edits-memory-child") => {
			let squares = args.get(2).and_then(|text| text.parse().ok()).unwrap_or(0);
			edit_rate::run_memory_child_entry(args.get(1).map_or("vec", String::as_str), squares);
		}
		Some("core") => run(Parts::CORE),
		Some("loaded") => run(Parts::LOADED),
		Some("edits") => run(Parts::EDITS),
		_ => run(Parts::ALL),
	}
}

/// Which parts of the benchmark to run.
struct Parts {
	core: bool,
	loaded: bool,
	edits: bool,
}

impl Parts {
	const CORE: Parts = Parts {
		core: true,
		loaded: false,
		edits: false,
	};
	const LOADED: Parts = Parts {
		core: false,
		loaded: true,
		edits: false,
	};
	const EDITS: Parts = Parts {
		core: false,
		loaded: false,
		edits: true,
	};
	const ALL: Parts = Parts {
		core: true,
		loaded: true,
		edits: true,
	};
}

fn run(parts: Parts) {
	print_conditions("at start");
	if parts.core {
		bench_core(SMALL_WORLD, REPEATS_SMALL);
		bench_core(LARGE_WORLD, REPEATS_LARGE);
	}
	if parts.loaded {
		bench_loaded();
	}
	if parts.edits {
		edit_rate::bench_edit_rate();
		big_base::bench_big_base();
	}
	println!();
	print_conditions("at end");
}
