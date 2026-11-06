//! Region-sharding decision benchmark: one store with parallel phases (design A) against one store per region with
//! mailboxes and migration (design B), on an invented zombie-like workload. Also measures what a handle that goes
//! through a directory costs and what migrating an entity costs.
//!
//!     cargo run --release -p pz-entities --example shard_bench -- case --design b --entities 1000000 \
//!         --regions 64 --threads 8                     # one timed case, prints one ROW line
//!     cargo run --release -p pz-entities --example shard_bench -- check    # same world for 1, 4, 8 workers
//!     cargo run --release -p pz-entities --example shard_bench -- handles  # lookup cost through a directory
//!     cargo run --release -p pz-entities --example shard_bench -- migrate  # cost of moving an entity
//!
//! Pin a run to cores with `taskset`; the worker pool never changes the affinity it inherits. All data is invented.

// Components carry fields only to give them a realistic size.
#![allow(dead_code)]

#[path = "shard_bench/micro.rs"]
mod micro;
#[path = "shard_bench/model.rs"]
mod model;
#[path = "shard_bench/sharded.rs"]
mod sharded;
#[path = "shard_bench/single_world.rs"]
mod single_world;
#[path = "shard_bench/stats.rs"]
mod stats;

use std::time::Instant;

use model::{Geometry, cells_for};
use rayon::{ThreadPool, ThreadPoolBuilder};
use sharded::ShardedWorld;
use single_world::{PhaseTimes, SingleWorld};
use stats::{Stats, load_average, stats};

const SEED: u64 = 20_261_104;
const WARM_UP_TICKS: usize = 3;
const DEFAULT_REPEATS: usize = 7;
const DEFAULT_REPEAT_SECONDS: f64 = 0.25;
const MAX_TICKS_PER_REPEAT: usize = 400;
const CHECK_TICKS: usize = 24;

#[derive(Clone, Copy, PartialEq)]
enum Design {
	SingleWorld,
	/// One store whose entities are stored in grid-cell order.
	SingleWorldSorted,
	Sharded,
}

/// One world of either design behind the same three calls.
enum AnyWorld {
	Single(SingleWorld),
	Sharded(ShardedWorld),
}

impl AnyWorld {
	fn new(design: Design, entities: usize, regions: usize, threads: usize) -> AnyWorld {
		let geometry = Geometry::new(cells_for(entities), regions);
		match design {
			Design::SingleWorld | Design::SingleWorldSorted => {
				let batch = (entities / (threads * 8)).clamp(256, 8192) as u32;
				let sorted = design == Design::SingleWorldSorted;
				AnyWorld::Single(SingleWorld::new(geometry, SEED, entities, batch, sorted))
			}
			Design::Sharded => AnyWorld::Sharded(ShardedWorld::new(geometry, SEED, entities)),
		}
	}

	fn tick(&mut self, phases: &mut PhaseTimes) {
		match self {
			AnyWorld::Single(world) => world.tick(phases),
			AnyWorld::Sharded(world) => world.tick(phases),
		}
	}

	fn hash(&self) -> u64 {
		match self {
			AnyWorld::Single(world) => world.hash(),
			AnyWorld::Sharded(world) => world.hash(),
		}
	}

	fn messages_and_migrations(&self) -> (usize, usize) {
		match self {
			AnyWorld::Single(world) => (world.messages_last_tick, 0),
			AnyWorld::Sharded(world) => (world.messages_last_tick, world.migrations_last_tick),
		}
	}
}

fn design_name(design: Design) -> &'static str {
	match design {
		Design::SingleWorld => "A",
		Design::SingleWorldSorted => "A2",
		Design::Sharded => "B",
	}
}

fn pool(threads: usize) -> ThreadPool {
	ThreadPoolBuilder::new()
		.num_threads(threads)
		.thread_name(|n| format!("bench-{n}"))
		.build()
		.expect("pool starts")
}

fn main() {
	let args: Vec<String> = std::env::args().skip(1).collect();
	let option = |name: &str, default: &str| -> String {
		args.iter()
			.position(|arg| arg == name)
			.and_then(|at| args.get(at + 1).cloned())
			.unwrap_or_else(|| default.to_string())
	};
	match args.first().map(String::as_str) {
		Some("case") => run_case(&option),
		Some("check") => check_determinism(),
		Some("handles") => report_handle_costs(),
		Some("migrate") => report_migration_cost(),
		_ => eprintln!("usage: shard_bench case|check|handles|migrate [options]"),
	}
}

// ---------------------------------------------------------------------------------------------------------------
// Timed case

fn run_case(option: &dyn Fn(&str, &str) -> String) {
	let design = match option("--design", "b").as_str() {
		"a" => Design::SingleWorld,
		"a2" => Design::SingleWorldSorted,
		_ => Design::Sharded,
	};
	let entities: usize = option("--entities", "100000").parse().expect("number");
	let regions: usize = option("--regions", "16").parse().expect("number");
	let threads: usize = option("--threads", "1").parse().expect("number");
	let repeats: usize = option("--repeats", &DEFAULT_REPEATS.to_string())
		.parse()
		.expect("number");
	let repeat_seconds: f64 = option("--repeat-seconds", &DEFAULT_REPEAT_SECONDS.to_string())
		.parse()
		.expect("number");
	let label = option("--label", "");

	let load_before = load_average();
	let mut world = AnyWorld::new(design, entities, regions, threads);
	let pool = pool(threads);
	let mut phases = PhaseTimes::default();
	pool.install(|| {
		for _ in 0..WARM_UP_TICKS {
			world.tick(&mut phases);
		}
	});
	let ticks_per_repeat = calibrate(&mut world, &pool, repeat_seconds);

	let mut seconds_per_tick = Vec::new();
	let mut phases = PhaseTimes::default();
	let mut messages = 0usize;
	let mut migrations = 0usize;
	for _ in 0..repeats {
		let start = Instant::now();
		pool.install(|| {
			for _ in 0..ticks_per_repeat {
				world.tick(&mut phases);
				let (sent, moved) = world.messages_and_migrations();
				messages += sent;
				migrations += moved;
			}
		});
		seconds_per_tick.push(start.elapsed().as_secs_f64() / ticks_per_repeat as f64);
	}
	let load_after = load_average();
	let per_second: Stats = stats(seconds_per_tick.iter().map(|s| 1.0 / s).collect());
	let total_ticks = (repeats * ticks_per_repeat) as f64;
	let phase_ms: Vec<String> = phases
		.seconds
		.iter()
		.map(|s| format!("{:.3}", s * 1e3 / total_ticks))
		.collect();
	println!(
		"ROW\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{:.2}\t{}\t{:.0}\t{:.0}\t{}",
		design_name(design),
		entities,
		regions,
		threads,
		per_second.median,
		per_second.min,
		per_second.max,
		load_before,
		load_after,
		phase_ms.join(","),
		messages as f64 / total_ticks,
		migrations as f64 / total_ticks,
		label,
	);
}

/// How many ticks fill about `repeat_seconds`, from one measured tick.
fn calibrate(world: &mut AnyWorld, pool: &ThreadPool, repeat_seconds: f64) -> usize {
	let mut phases = PhaseTimes::default();
	let start = Instant::now();
	pool.install(|| world.tick(&mut phases));
	let one_tick = start.elapsed().as_secs_f64().max(1e-6);
	((repeat_seconds / one_tick).ceil() as usize).clamp(2, MAX_TICKS_PER_REPEAT)
}

// ---------------------------------------------------------------------------------------------------------------
// Determinism

/// Runs both designs at 1, 4 and 8 workers. For each region count (which decides who sends messages) every final
/// hash must be the same, across designs and worker counts.
fn check_determinism() {
	let entities = 100_000;
	let mut all_equal = true;
	for regions in [16usize, 64] {
		let mut results: Vec<(String, u64)> = Vec::new();
		for design in [
			Design::SingleWorld,
			Design::SingleWorldSorted,
			Design::Sharded,
		] {
			for threads in [1usize, 4, 8] {
				let mut world = AnyWorld::new(design, entities, regions, threads);
				let pool = pool(threads);
				let mut phases = PhaseTimes::default();
				pool.install(|| {
					for _ in 0..CHECK_TICKS {
						world.tick(&mut phases);
					}
				});
				let name = format!(
					"design {} regions {regions} workers {threads}",
					design_name(design)
				);
				println!("{name}: {:016x}", world.hash());
				results.push((name, world.hash()));
			}
		}
		let equal = results.iter().all(|(_, hash)| *hash == results[0].1);
		println!(
			"{regions} regions, {} runs, {CHECK_TICKS} ticks each: {}",
			results.len(),
			if equal { "ALL IDENTICAL" } else { "MISMATCH" }
		);
		all_equal &= equal;
	}
	assert!(all_equal, "worlds differ");
}

// ---------------------------------------------------------------------------------------------------------------
// Handle and migration micro measurements

fn report_handle_costs() {
	let load = load_average();
	for count in [100_000usize, 1_000_000] {
		println!("### {count} entities, load average {load:.1}, 100,000 random lookups\n");
		println!("| case | median ns | min | max |");
		println!("|---|---:|---:|---:|");
		let prototype = micro::lookup_costs(count, 11);
		let real = [1u16, 16, 64]
			.into_iter()
			.flat_map(|shards| micro::facade_lookup_costs(count, shards, 11));
		for (label, s) in prototype.into_iter().chain(real) {
			println!(
				"| {label} | {:.1} | {:.1} | {:.1} |",
				s.median, s.min, s.max
			);
		}
		println!();
	}
}

fn report_migration_cost() {
	let load = load_average();
	for (count, moved) in [(200_000usize, 50_000usize), (1_000_000, 50_000)] {
		let s = micro::migration_cost(count, moved, 9);
		println!(
			"migrate {moved} entities between two stores holding {count} in all (load {load:.1}): median {:.1} ns per entity (min {:.1}, max {:.1})",
			s.median, s.min, s.max
		);
		let real = micro::facade_migration_cost(count, moved, 9);
		println!(
			"real Entities::migrate, {moved} entities, two shards holding {count} in all (load {load:.1}): median {:.1} ns per entity (min {:.1}, max {:.1})",
			real.median, real.min, real.max
		);
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A world small enough for a test: 32 cells a side, about two entities per cell.
	fn small_world_hash(design: Design, regions: usize, threads: usize) -> u64 {
		let geometry = Geometry::new(32, regions);
		let entities = 2_000;
		let pool = pool(threads);
		let mut phases = PhaseTimes::default();
		match design {
			Design::SingleWorld | Design::SingleWorldSorted => {
				let sorted = design == Design::SingleWorldSorted;
				let mut world = SingleWorld::new(geometry, SEED, entities, 64, sorted);
				pool.install(|| (0..30).for_each(|_| world.tick(&mut phases)));
				assert_eq!(world.entity_count() as usize, entities);
				world.hash()
			}
			Design::Sharded => {
				let mut world = ShardedWorld::new(geometry, SEED, entities);
				pool.install(|| (0..30).for_each(|_| world.tick(&mut phases)));
				assert_eq!(world.entity_count() as usize, entities);
				assert!(world.directory_is_consistent());
				world.hash()
			}
		}
	}

	/// The region count decides which neighbours are "in another region" and so who sends messages: worlds with
	/// different region counts differ by design. For one region count, both designs and every worker count agree.
	#[test]
	fn both_designs_give_the_same_world_for_any_worker_count() {
		for regions in [8, 16, 64] {
			let reference = small_world_hash(Design::SingleWorld, regions, 1);
			for threads in [1, 4, 8] {
				assert_eq!(
					small_world_hash(Design::SingleWorld, regions, threads),
					reference,
					"single world, {regions} regions, {threads} workers"
				);
				assert_eq!(
					small_world_hash(Design::SingleWorldSorted, regions, threads),
					reference,
					"single world in cell order, {regions} regions, {threads} workers"
				);
				assert_eq!(
					small_world_hash(Design::Sharded, regions, threads),
					reference,
					"sharded, {regions} regions, {threads} workers"
				);
			}
		}
	}
}
