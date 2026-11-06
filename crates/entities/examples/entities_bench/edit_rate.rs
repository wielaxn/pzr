//! Edit-rate case of the entity benchmark: how cheap are edits of the packed store, for three ways of holding the
//! per-square ordered object list ([`super::edit_layouts`])? Places, removes, a mixed walk-and-edit workload,
//! promotion of packed objects to entities, allocations per edit and memory per object.
//!
//! Every layout gets the same invented grid (1 to 5 objects per square, mean 3) and the same pre-drawn operation
//! streams, so no random numbers are drawn inside a timed loop. All data is invented.

use std::hint::black_box;
use std::process::Command;
use std::time::Instant;

use pz_core::WorldRng;
use pz_entities::{Entities, EntityKind, Handle, WorldObjectKind};

use super::edit_layouts::{
	InlineFour, Object, RoomyArenas, SmallVecFour, SquareLayout, Store, TightArenas, VecPerSquare,
};
use super::{
	ObjectState, SEED, Sprite, SquarePosition, Stats, ns_per, resident_kib, seconds, stats,
};
use pz_probe_kit::counting_alloc::{self, counts};

/// Grid sizes, both a whole number of 8 by 8 chunks: 224 x 224 is 50,176 squares (about 50,000), 704 x 704 is
/// 495,616 squares (about ten times that).
pub const SMALL_SQUARES: usize = 224 * 224;
pub const LARGE_SQUARES: usize = 704 * 704;
const GRID_WIDTH_SMALL: usize = 224;
const MAX_OBJECTS_PER_SQUARE: u64 = 5;
pub const EDIT_REPEATS: usize = 7;
const MEMORY_PROCESS_REPEATS: usize = 5;
/// Promotions in one second at the rate the owner asked about.
const PROMOTIONS_PER_SECOND: usize = 10_000;
/// Share of the mixed workload that walks a square list (the rest is edits, half places and half removes).
const WALK_SHARE_PERCENT: u64 = 90;
const EDIT_SHARE_DENOMINATOR: u64 = 100;
const EDIT_SEED_OFFSET: u64 = 100;

const LAYOUT_KEYS: [&str; 5] = ["vec", "inline", "smallvec", "arena2", "arena4"];

#[derive(Clone, Copy)]
enum Phase {
	PlaceEnd,
	RemoveAfterEnd,
	PlaceRandom,
	RemoveAfterRandom,
	Churn,
	Mixed,
	WalksOnly,
	Promote,
}

const PHASE_COUNT: usize = 8;
const PHASE_LABELS: [&str; PHASE_COUNT] = [
	"place at end",
	"remove random object (after the end places)",
	"place at random position",
	"remove random object (after the random places)",
	"steady churn: place at random position, then remove random",
	"mixed: 90% walks, 10% edits (per operation)",
	"walks only, same stream (baseline)",
	"promote packed object to entity, 10,000 per second",
];

// ---------------------------------------------------------------------------------------------------------------
// Grid and operation streams

/// Index in `0..bound` from a 32-bit random value, without a division.
fn index_in(pick: u32, bound: usize) -> usize {
	((u64::from(pick) * bound as u64) >> 32) as usize
}

fn invented_object(number: usize) -> Object {
	let bytes = (number as u32).to_le_bytes();
	Object::packed(
		number as u32 & 0x00ff_ffff,
		(number & 0x7fff) as u16,
		[bytes[0], bytes[1], bytes[2], bytes[3], 0, 0],
	)
}

/// Fills a store with 1 to 5 objects on every square. Ends with the dirty bits cleared.
fn build_store<L: SquareLayout>(squares: usize) -> Store<L> {
	let mut store = Store::<L>::new(squares);
	let mut rng = WorldRng::from_seed(SEED + 2);
	let mut list = Vec::with_capacity(MAX_OBJECTS_PER_SQUARE as usize);
	for square in 0..squares {
		list.clear();
		let count = 1 + rng.below(MAX_OBJECTS_PER_SQUARE) as usize;
		list.extend((0..count).map(|n| invented_object(square * 8 + n)));
		store.layout.fill_square(square, &list);
	}
	store.layout.finish_build();
	store.clear_dirty();
	store
}

/// Squares and random picks drawn up front for one phase.
struct Ops {
	squares: Vec<u32>,
	picks: Vec<u32>,
}

impl Ops {
	fn draw(rng: &mut WorldRng, count: usize, squares: usize) -> Ops {
		Ops {
			squares: (0..count)
				.map(|_| rng.below(squares as u64) as u32)
				.collect(),
			picks: (0..count).map(|_| rng.next_u32()).collect(),
		}
	}

	fn len(&self) -> usize {
		self.squares.len()
	}
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MixedOp {
	Walk,
	Place,
	Remove,
}

struct Workload {
	squares: usize,
	place_end: Ops,
	remove_after_end: Ops,
	place_random: Ops,
	remove_after_random: Ops,
	churn_place: Ops,
	churn_remove: Ops,
	mixed: Ops,
	mixed_kinds: Vec<MixedOp>,
	promote: Ops,
}

impl Workload {
	/// One operation per square for each single-purpose phase, four per square for churn and the mixed stream.
	fn draw(squares: usize) -> Workload {
		let mut rng = WorldRng::from_seed(SEED + EDIT_SEED_OFFSET);
		let mut ops = |count| Ops::draw(&mut rng, count, squares);
		let place_end = ops(squares);
		let remove_after_end = ops(squares);
		let place_random = ops(squares);
		let remove_after_random = ops(squares);
		let churn_place = ops(2 * squares);
		let churn_remove = ops(2 * squares);
		let mixed = ops(4 * squares);
		let promote = ops(2 * PROMOTIONS_PER_SECOND);
		let mixed_kinds = Self::draw_mixed_kinds(&mixed);
		Workload {
			squares,
			place_end,
			remove_after_end,
			place_random,
			remove_after_random,
			churn_place,
			churn_remove,
			mixed,
			mixed_kinds,
			promote,
		}
	}

	/// 90% walks; the other 10% split evenly between places and removes. Uses the stream's own picks.
	fn draw_mixed_kinds(mixed: &Ops) -> Vec<MixedOp> {
		mixed
			.picks
			.iter()
			.map(|&pick| {
				let slot = (u64::from(pick) * EDIT_SHARE_DENOMINATOR) >> 32;
				match slot {
					s if s < WALK_SHARE_PERCENT => MixedOp::Walk,
					s if s < WALK_SHARE_PERCENT
						+ (EDIT_SHARE_DENOMINATOR - WALK_SHARE_PERCENT) / 2 =>
					{
						MixedOp::Place
					}
					_ => MixedOp::Remove,
				}
			})
			.collect()
	}

	fn walk_count(&self) -> usize {
		self.mixed_kinds
			.iter()
			.filter(|&&k| k == MixedOp::Walk)
			.count()
	}
}

// ---------------------------------------------------------------------------------------------------------------
// The operations being timed

fn place_at_end<L: SquareLayout>(store: &mut Store<L>, ops: &Ops) {
	for (i, &square) in ops.squares.iter().enumerate() {
		store.place_at_end(square as usize, invented_object(i));
	}
}

fn place_at_random_position<L: SquareLayout>(store: &mut Store<L>, ops: &Ops) {
	for i in 0..ops.len() {
		place_random(store, ops, i);
	}
}

fn place_random<L: SquareLayout>(store: &mut Store<L>, ops: &Ops, i: usize) {
	let square = ops.squares[i] as usize;
	let length = store.objects(square).len();
	store.place_at(
		square,
		index_in(ops.picks[i], length + 1),
		invented_object(i),
	);
}

/// Removes a random object of the first non-empty square at or after the drawn one.
fn remove_random<L: SquareLayout>(store: &mut Store<L>, ops: &Ops, i: usize) {
	let mut square = ops.squares[i] as usize;
	loop {
		let length = store.objects(square).len();
		if length > 0 {
			black_box(store.remove_at(square, index_in(ops.picks[i], length)));
			return;
		}
		square = (square + 1) % store.squares();
	}
}

fn remove_random_objects<L: SquareLayout>(store: &mut Store<L>, ops: &Ops) {
	for i in 0..ops.len() {
		remove_random(store, ops, i);
	}
}

fn steady_churn<L: SquareLayout>(store: &mut Store<L>, place: &Ops, remove: &Ops) {
	for i in 0..place.len() {
		place_random(store, place, i);
		remove_random(store, remove, i);
	}
}

fn walk_square<L: SquareLayout>(store: &Store<L>, square: usize) -> u64 {
	store
		.objects(square)
		.iter()
		.map(|object| u64::from(object.sprite) + u64::from(object.flags))
		.sum()
}

/// The mixed stream; with `edits` false every operation is a walk (the baseline).
fn mixed_stream<L: SquareLayout>(store: &mut Store<L>, load: &Workload, edits: bool) -> u64 {
	let mut total = 0;
	for (i, kind) in load.mixed_kinds.iter().enumerate() {
		let square = load.mixed.squares[i] as usize;
		match kind {
			MixedOp::Place if edits => place_random(store, &load.mixed, i),
			MixedOp::Remove if edits => remove_random(store, &load.mixed, i),
			_ => total += walk_square(store, square),
		}
	}
	black_box(total)
}

/// Finds a packed object near the drawn spot, promotes it to an entity and keeps the handle. Returns whether
/// anything was promoted (a square can hold only entities).
fn promote_one<L: SquareLayout>(
	store: &mut Store<L>,
	entities: &mut Entities,
	handles: &mut Vec<Handle>,
	ops: &Ops,
	i: usize,
) -> bool {
	let square = ops.squares[i] as usize;
	let list = store.objects(square);
	if list.is_empty() {
		return false;
	}
	let first = index_in(ops.picks[i], list.len());
	let Some(index) = (0..list.len())
		.map(|step| (first + step) % list.len())
		.find(|&index| !list[index].is_entity())
	else {
		return false;
	};
	let packed = list[index];
	let handle = entities.spawn::<WorldObjectKind, _>((
		SquarePosition {
			x: (square % GRID_WIDTH_SMALL) as i32,
			y: (square / GRID_WIDTH_SMALL) as i32,
			z: 0,
		},
		Sprite(packed.sprite),
		ObjectState {
			health: u16::from_le_bytes([packed.state[0], packed.state[1]]),
			material: packed.state[2],
			owner: packed.state[3],
		},
	));
	store.replace_at(square, index, Object::entity(handle.to_raw().0));
	handles.push(handle);
	true
}

/// Promotes `target` objects, drawing from the stream until that many were promoted. Returns the handles.
fn promote_many<L: SquareLayout>(
	store: &mut Store<L>,
	entities: &mut Entities,
	ops: &Ops,
	target: usize,
) -> Vec<Handle> {
	let mut handles = Vec::with_capacity(target);
	let mut draw = 0;
	while handles.len() < target {
		promote_one(store, entities, &mut handles, ops, draw);
		draw += 1;
	}
	handles
}

/// Every handle kept still names a live entity whose id sits in a square list, and the lists hold no other.
fn check_promotions<L: SquareLayout>(store: &Store<L>, entities: &Entities, handles: &[Handle]) {
	let mut in_lists = 0;
	for square in 0..store.squares() {
		for object in store.objects(square).iter().filter(|o| o.is_entity()) {
			let handle = Handle::from_raw(object.entity_raw(), EntityKind::WorldObject.code())
				.expect("a stored handle is valid");
			assert!(entities.is_alive(handle), "the list names a live entity");
			in_lists += 1;
		}
	}
	assert_eq!(in_lists, handles.len(), "one list element per promotion");
	for handle in handles {
		assert!(entities.resolve(*handle).is_ok(), "the handle stayed valid");
	}
}

// ---------------------------------------------------------------------------------------------------------------
// One repeat of every phase

struct Recorder {
	counting: bool,
	ns_per_op: [f64; PHASE_COUNT],
	allocations_per_op: [f64; PHASE_COUNT],
}

impl Recorder {
	fn new(counting: bool) -> Recorder {
		Recorder {
			counting,
			ns_per_op: [f64::NAN; PHASE_COUNT],
			allocations_per_op: [f64::NAN; PHASE_COUNT],
		}
	}

	fn phase(&mut self, phase: Phase, operations: usize, work: impl FnOnce()) {
		let before = self.counting.then(counts);
		let elapsed = seconds(work);
		let slot = phase as usize;
		self.ns_per_op[slot] = ns_per(operations, elapsed);
		if let Some(before) = before {
			let made = counts().since(before).allocations;
			self.allocations_per_op[slot] = made as f64 / operations as f64;
		}
	}
}

struct RepeatResult {
	recorder: Recorder,
	/// Edit cost inside the mixed stream: the mixed time minus the walks priced at the baseline walk cost.
	implied_edit_ns: f64,
}

fn run_repeat<L: SquareLayout>(load: &Workload, counting: bool) -> RepeatResult {
	counting_alloc::set_counting(counting);
	let mut store = build_store::<L>(load.squares);
	let mut recorder = Recorder::new(counting);

	recorder.phase(Phase::PlaceEnd, load.place_end.len(), || {
		place_at_end(&mut store, &load.place_end)
	});
	recorder.phase(Phase::RemoveAfterEnd, load.remove_after_end.len(), || {
		remove_random_objects(&mut store, &load.remove_after_end)
	});
	recorder.phase(Phase::PlaceRandom, load.place_random.len(), || {
		place_at_random_position(&mut store, &load.place_random)
	});
	recorder.phase(
		Phase::RemoveAfterRandom,
		load.remove_after_random.len(),
		|| remove_random_objects(&mut store, &load.remove_after_random),
	);
	recorder.phase(Phase::Churn, 2 * load.churn_place.len(), || {
		steady_churn(&mut store, &load.churn_place, &load.churn_remove)
	});
	recorder.phase(Phase::Mixed, load.mixed.len(), || {
		mixed_stream(&mut store, load, true);
	});
	recorder.phase(Phase::WalksOnly, load.mixed.len(), || {
		mixed_stream(&mut store, load, false);
	});

	let mut entities = Entities::new();
	let mut handles = Vec::new();
	recorder.phase(Phase::Promote, PROMOTIONS_PER_SECOND, || {
		handles = promote_many(
			&mut store,
			&mut entities,
			&load.promote,
			PROMOTIONS_PER_SECOND,
		);
	});
	if counting {
		check_promotions(&store, &entities, &handles);
	}
	counting_alloc::set_counting(false);

	let edits = (load.mixed.len() - load.walk_count()) as f64;
	let walk_ns = recorder.ns_per_op[Phase::WalksOnly as usize];
	let mixed_total = recorder.ns_per_op[Phase::Mixed as usize] * load.mixed.len() as f64;
	let implied_edit_ns = (mixed_total - load.walk_count() as f64 * walk_ns) / edits;
	RepeatResult {
		recorder,
		implied_edit_ns,
	}
}

// ---------------------------------------------------------------------------------------------------------------
// Memory, in a fresh process per run

fn memory_child<L: SquareLayout>(squares: usize) {
	let load = Workload::draw(squares);
	counting_alloc::set_counting(true);
	let (live_before, rss_before) = (counts().live_bytes, resident_kib());
	let mut store = build_store::<L>(squares);
	let (live_built, rss_built) = (counts().live_bytes, resident_kib());
	steady_churn(&mut store, &load.churn_place, &load.churn_remove);
	let (live_churned, rss_churned) = (counts().live_bytes, resident_kib());
	counting_alloc::set_counting(false);

	let objects: usize = (0..squares).map(|s| store.objects(s).len()).sum();
	let per_object = |bytes: f64| bytes / objects as f64;
	println!("objects={objects}");
	println!(
		"live_built={}",
		per_object((live_built - live_before) as f64)
	);
	println!(
		"live_churned={}",
		per_object((live_churned - live_before) as f64)
	);
	println!(
		"rss_built={}",
		per_object((rss_built - rss_before) as f64 * 1024.0)
	);
	println!(
		"rss_churned={}",
		per_object((rss_churned - rss_before) as f64 * 1024.0)
	);
}

fn run_memory_child(key: &str, squares: usize) -> Vec<(String, f64)> {
	let output = Command::new(std::env::current_exe().expect("own path"))
		.args(["edits-memory-child", key, &squares.to_string()])
		.output()
		.expect("child runs");
	String::from_utf8_lossy(&output.stdout)
		.lines()
		.filter_map(|line| line.split_once('='))
		.map(|(k, v)| (k.to_owned(), v.parse().unwrap_or(f64::NAN)))
		.collect()
}

/// A layout visited by key; lets one generic function run for each layout without trait objects.
trait LayoutVisitor {
	fn visit<L: SquareLayout>(&mut self);
}

fn visit_layout(key: &str, visitor: &mut impl LayoutVisitor) {
	match key {
		"vec" => visitor.visit::<VecPerSquare>(),
		"inline" => visitor.visit::<InlineFour>(),
		"smallvec" => visitor.visit::<SmallVecFour>(),
		"arena2" => visitor.visit::<TightArenas>(),
		"arena4" => visitor.visit::<RoomyArenas>(),
		other => panic!("unknown layout {other}"),
	}
}

struct MemoryChild(usize);

impl LayoutVisitor for MemoryChild {
	fn visit<L: SquareLayout>(&mut self) {
		memory_child::<L>(self.0);
	}
}

pub fn run_memory_child_entry(key: &str, squares: usize) {
	visit_layout(key, &mut MemoryChild(squares));
}

// ---------------------------------------------------------------------------------------------------------------
// Self-check against a plain model, then the report

/// Random operations on a small grid, compared with a `Vec<Vec<Object>>` model after every batch.
fn self_check<L: SquareLayout>() {
	let squares = 4 * 64;
	let mut store = Store::<L>::new(squares);
	let mut model: Vec<Vec<Object>> = vec![Vec::new(); squares];
	let mut rng = WorldRng::from_seed(SEED + 7);
	for step in 0..60_000usize {
		let square = rng.below(squares as u64) as usize;
		let length = model[square].len();
		// Grow some squares well past the inline size so that every room size of the arena is used.
		let place_bias = if square.is_multiple_of(17) { 7 } else { 5 };
		match rng.below(10) {
			n if n < 2 => {
				store.place_at_end(square, invented_object(step));
				model[square].push(invented_object(step));
			}
			n if n < place_bias => {
				let index = rng.below(length as u64 + 1) as usize;
				store.place_at(square, index, invented_object(step));
				model[square].insert(index, invented_object(step));
			}
			n if n < 9 && length > 0 => {
				let index = rng.below(length as u64) as usize;
				assert_eq!(store.remove_at(square, index), model[square].remove(index));
			}
			_ if length > 0 => {
				let index = rng.below(length as u64) as usize;
				let entity = Object::entity(0x0123_4567_89ab_cdef ^ step as u64);
				store.replace_at(square, index, entity);
				model[square][index] = entity;
			}
			_ => {}
		}
		if step % 5_000 == 0 {
			for (s, expected) in model.iter().enumerate() {
				assert_eq!(store.objects(s), expected.as_slice(), "{}", L::NAME);
			}
		}
	}
	for (s, expected) in model.iter().enumerate() {
		assert_eq!(store.objects(s), expected.as_slice(), "{}", L::NAME);
	}
	assert_eq!(
		Object::entity(0xdead_beef_0000_0001).entity_raw(),
		0xdead_beef_0000_0001
	);
}

struct SelfCheck;

impl LayoutVisitor for SelfCheck {
	fn visit<L: SquareLayout>(&mut self) {
		self_check::<L>();
	}
}

struct LayoutReport {
	name: &'static str,
	ns_per_op: Vec<Stats>,
	allocations_per_op: [f64; PHASE_COUNT],
	implied_edit_ns: Stats,
}

struct Measure<'a> {
	load: &'a Workload,
	reports: Vec<LayoutReport>,
}

impl LayoutVisitor for Measure<'_> {
	fn visit<L: SquareLayout>(&mut self) {
		let counted = run_repeat::<L>(self.load, true);
		let repeats: Vec<RepeatResult> = (0..EDIT_REPEATS)
			.map(|_| run_repeat::<L>(self.load, false))
			.collect();
		let ns_per_op = (0..PHASE_COUNT)
			.map(|phase| {
				stats(
					repeats
						.iter()
						.map(|r| r.recorder.ns_per_op[phase])
						.collect(),
				)
			})
			.collect();
		self.reports.push(LayoutReport {
			name: L::NAME,
			ns_per_op,
			allocations_per_op: counted.recorder.allocations_per_op,
			implied_edit_ns: stats(repeats.iter().map(|r| r.implied_edit_ns).collect()),
		});
	}
}

fn cell(s: &Stats) -> String {
	format!("{:.1} ({:.1} to {:.1})", s.median, s.min, s.max)
}

fn print_timing_tables(reports: &[LayoutReport]) {
	let header: String = reports.iter().map(|r| format!(" {} |", r.name)).collect();
	let rule: String = reports.iter().map(|_| "---:|").collect();
	println!("\nns per operation, median (min to max) of {EDIT_REPEATS} repeats\n");
	println!("| phase |{header}");
	println!("|---|{rule}");
	for phase in 0..PHASE_COUNT {
		let cells: String = reports
			.iter()
			.map(|r| format!(" {} |", cell(&r.ns_per_op[phase])))
			.collect();
		println!("| {} |{cells}", PHASE_LABELS[phase]);
	}
	let implied: String = reports
		.iter()
		.map(|r| format!(" {} |", cell(&r.implied_edit_ns)))
		.collect();
	println!("| implied cost of one edit inside the mixed stream |{implied}");

	println!("\noperations per second (millions), from the median\n");
	println!("| phase |{header}");
	println!("|---|{rule}");
	for phase in [
		Phase::PlaceEnd,
		Phase::PlaceRandom,
		Phase::RemoveAfterRandom,
		Phase::Churn,
		Phase::Mixed,
	] {
		let cells: String = reports
			.iter()
			.map(|r| format!(" {:.1} |", 1e3 / r.ns_per_op[phase as usize].median))
			.collect();
		println!("| {} |{cells}", PHASE_LABELS[phase as usize]);
	}

	println!("\nallocations per operation (counting allocator, one separate untimed run)\n");
	println!("| phase |{header}");
	println!("|---|{rule}");
	for phase in 0..PHASE_COUNT {
		let cells: String = reports
			.iter()
			.map(|r| format!(" {:.4} |", r.allocations_per_op[phase]))
			.collect();
		println!("| {} |{cells}", PHASE_LABELS[phase]);
	}
}

fn field_of(memory: &[(String, f64)], field: &str) -> f64 {
	memory
		.iter()
		.find(|(k, _)| k == field)
		.map_or(f64::NAN, |(_, v)| *v)
}

fn print_memory_table(squares: usize) {
	println!(
		"\nmemory per object in bytes, median of {MEMORY_PROCESS_REPEATS} fresh processes (min to max in brackets)\n"
	);
	println!(
		"| layout | requested after build | requested after churn | resident after build | resident after churn |"
	);
	println!("|---|---:|---:|---:|---:|");
	for key in LAYOUT_KEYS {
		let runs: Vec<_> = (0..MEMORY_PROCESS_REPEATS)
			.map(|_| run_memory_child(key, squares))
			.collect();
		let column = |field: &str| {
			let s = stats(runs.iter().map(|run| field_of(run, field)).collect());
			format!("{:.1} ({:.1} to {:.1})", s.median, s.min, s.max)
		};
		println!(
			"| {key} | {} | {} | {} | {} |",
			column("live_built"),
			column("live_churned"),
			column("rss_built"),
			column("rss_churned"),
		);
	}
	println!(
		"\nrequested = bytes asked of the allocator (no malloc overhead); resident = growth of the process's resident memory"
	);
}

fn bench_scale(name: &str, squares: usize) {
	let load = Workload::draw(squares);
	println!(
		"\n### Edit rate, {name}: {squares} squares, about {} objects, 1 to 5 per square\n",
		squares * 3
	);
	let mut measure = Measure {
		load: &load,
		reports: Vec::new(),
	};
	for key in LAYOUT_KEYS {
		visit_layout(key, &mut measure);
	}
	print_timing_tables(&measure.reports);
	print_memory_table(squares);
}

pub fn bench_edit_rate() {
	for key in LAYOUT_KEYS {
		visit_layout(key, &mut SelfCheck);
	}
	println!("self-check against a plain model: ok for every layout");
	let started = Instant::now();
	bench_scale("small", SMALL_SQUARES);
	bench_scale("ten times larger", LARGE_SQUARES);
	println!(
		"\nedit-rate part took {:.0} s",
		started.elapsed().as_secs_f64()
	);
}
