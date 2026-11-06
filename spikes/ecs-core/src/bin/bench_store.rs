//! Rust port of eldritch engine (C++) by its author, Apache-2.0 (the store under test). Throwaway spike.
//!
//! Head to head, same workloads, same process, rows interleaved: `hecs` (through the entity-store spike's
//! facade) against the ported archetype store. The workload, kernels, components and timing harness are the
//! entity-store spike's own files (`#[path]`), so nothing is written twice.
//!
//! Usage: `bench_store [groups]` with groups from `abcdefgk` (default all). Release build for numbers.

#![allow(dead_code, unused_imports)]

#[path = "../../../entity-store/src/components.rs"]
mod components;
#[path = "../../../entity-store/src/facade.rs"]
mod facade;
#[path = "../../../entity-store/src/harness.rs"]
mod harness;
#[path = "../../../entity-store/src/workload.rs"]
mod workload;

use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};

use ecs_core_spike::store::{Added, CommandBuffer, Entity, Has, Mutated, QueryState, Store, With};
use hecs::PreparedQuery;
use rayon::prelude::*;
use rayon::{ThreadPool, ThreadPoolBuilder};

use components::*;
use facade::{Bundle as _, Commands, Entities, EntityId};
use harness::{Table, measure, measure_cold};
use workload::{Rng, Spec, build, integrate, random_zombie, think};

// A counting allocator: bytes in use, for the memory-per-entity row.
struct Counting;
static LIVE: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
	unsafe fn alloc(&self, l: Layout) -> *mut u8 {
		LIVE.fetch_add(l.size(), Ordering::Relaxed);
		unsafe { System.alloc(l) }
	}
	unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
		LIVE.fetch_sub(l.size(), Ordering::Relaxed);
		unsafe { System.dealloc(p, l) }
	}
	unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
		LIVE.fetch_add(n, Ordering::Relaxed);
		LIVE.fetch_sub(l.size(), Ordering::Relaxed);
		unsafe { System.realloc(p, l, n) }
	}
}
#[global_allocator]
static ALLOC: Counting = Counting;

const DT: f32 = 0.1;
const RUNS: usize = 15;

type HMover = (&'static mut Position, &'static Velocity);
type HThinker = hecs::With<
	(
		&'static mut Position,
		&'static mut Velocity,
		&'static mut Health,
		&'static mut ZombieState,
	),
	&'static Zombie,
>;
type PMover = (&'static mut Position, &'static Velocity);
type PThinker = (
	&'static mut Position,
	&'static mut Velocity,
	&'static mut Health,
	&'static mut ZombieState,
);
type PTags = (
	Entity,
	Has<Crawling>,
	Has<Stunned>,
	Has<OnFire>,
	Has<Attacking>,
);
type HTags = hecs::With<
	(
		hecs::Entity,
		hecs::Satisfies<&'static Crawling>,
		hecs::Satisfies<&'static Stunned>,
		hecs::Satisfies<&'static OnFire>,
		hecs::Satisfies<&'static Attacking>,
	),
	&'static Zombie,
>;

fn pool(threads: usize) -> ThreadPool {
	ThreadPoolBuilder::new()
		.num_threads(threads)
		.build()
		.expect("thread pool")
}

fn pick(bits: u64, tick: u32, per_mille: u64) -> Option<u64> {
	let mut h = bits ^ (u64::from(tick) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
	h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
	h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
	h ^= h >> 31;
	(h % 1000 < per_mille).then_some(h >> 16)
}

// --- the same world in the ported store -------------------------------------------------------------

struct PortWorld {
	store: Store,
	zombies: Vec<Entity>,
	all: Vec<Entity>,
}

fn pos(rng: &mut Rng) -> Position {
	Position {
		x: rng.unit() * 600.0,
		y: rng.unit() * 600.0,
		z: 0.0,
	}
}

fn build_port(spec: &Spec, seed: u64) -> PortWorld {
	let mut rng = Rng::new(seed);
	let mut store = Store::new();
	let mut all = Vec::new();
	let mut players = 0u64;
	for _ in 0..spec.players {
		all.push(store.spawn((Player, pos(&mut rng), Velocity::default(), Health(100.0))));
		players += 1;
	}
	for _ in 0..spec.animals {
		all.push(store.spawn((
			Animal,
			pos(&mut rng),
			Velocity { x: 0.1, y: 0.0 },
			Health(20.0),
		)));
	}
	for _ in 0..spec.vehicles {
		let _ = rng.below(players);
		all.push(store.spawn((
			Vehicle,
			pos(&mut rng),
			Velocity::default(),
			Seats([None; 4]),
		)));
	}
	for _ in 0..spec.items {
		all.push(store.spawn((GroundItem, pos(&mut rng))));
	}
	let mut zombies = Vec::new();
	for _ in 0..spec.zombies {
		let _ = rng.below(4);
		let z = random_zombie(&mut rng).into_parts();
		let e = store.spawn(z);
		if spec.fragmented {
			if rng.below(100) < 15 {
				store.insert(e, Crawling);
			}
			if rng.below(100) < 10 {
				store.insert(e, Stunned);
			}
			if rng.below(100) < 5 {
				store.insert(e, OnFire);
			}
			if rng.below(100) < 10 {
				store.insert(e, Attacking);
			}
		}
		zombies.push(e);
		all.push(e);
	}
	PortWorld {
		store,
		zombies,
		all,
	}
}

fn h_world(spec: &Spec) -> Entities {
	build(spec, 1).entities
}
fn p_world(spec: &Spec) -> Store {
	build_port(spec, 1).store
}

// --- (a) sequential iteration -----------------------------------------------------------------------

fn sequential() {
	let t = Table::new("(a) sequential iteration, per tick", "us", 1e3);
	for (label, spec, ticks) in [
		("5k zombies + 300 others", Spec::standard(false), 400),
		(
			"5k zombies + 300 others, tag combinations",
			Spec::standard(true),
			400,
		),
		("50k zombies + 300 others", Spec::large(), 200),
	] {
		let n = spec.zombies;
		let layouts_h = build(&spec, 1).entities.layouts();
		let layouts_p = build_port(&spec, 1).store.layouts();
		let hs = || h_world(&spec);
		let ps = || p_world(&spec);
		let s = measure(RUNS, ticks, hs, |e, _| {
			for (p, v) in e.query_mut::<HMover>() {
				integrate(p, v, DT);
			}
		});
		t.row(
			&format!("hecs  light, query_mut, {label}"),
			s,
			&format!("{layouts_h} layouts"),
		);
		let s = measure(RUNS, ticks, ps, |st, _| {
			for (p, v) in st.query_mut::<PMover>().iter() {
				integrate(p, v, DT);
			}
		});
		t.row(
			&format!("port  light, query_mut, {label}"),
			s,
			&format!("{layouts_p} layouts"),
		);
		let s = measure(RUNS, ticks, ps, |st, _| {
			st.query_mut::<PMover>()
				.for_each(|(p, v)| integrate(p, v, DT));
		});
		t.row(
			&format!("port  light, query_mut + for_each, {label}"),
			s,
			"",
		);
		let s = measure(RUNS, ticks, ps, |st, _| {
			let mut q = st.query_mut::<PMover>();
			for chunk in q.chunks() {
				for (p, v) in chunk {
					integrate(p, v, DT);
				}
			}
		});
		t.row(
			&format!("port  light, query_mut + nested chunk loops, {label}"),
			s,
			"",
		);
		let s = measure(RUNS, ticks, ps, |st, _| {
			let mut q = st.query_mut::<PMover>();
			for (p, v) in q.chunks().flatten() {
				integrate(p, v, DT);
			}
		});
		t.row(
			&format!("port  light, query_mut + chunks().flatten(), {label}"),
			s,
			"",
		);
		let s = measure(RUNS, ticks, hs, |e, _| {
			let mut q = e.query::<HMover>();
			for (p, v) in q.iter() {
				integrate(p, v, DT);
			}
		});
		t.row(
			&format!("hecs  light, query (runtime borrow), {label}"),
			s,
			"",
		);
		let s = measure(RUNS, ticks, ps, |st, _| {
			let mut q = st.query::<PMover>();
			for (p, v) in q.iter() {
				integrate(p, v, DT);
			}
		});
		t.row(
			&format!("port  light, query (column flags), {label}"),
			s,
			"",
		);
		let s = measure(
			RUNS,
			ticks,
			|| (hs(), PreparedQuery::<HMover>::new()),
			|(e, q), _| {
				for (p, v) in q.query_mut(e.raw_mut()) {
					integrate(p, v, DT);
				}
			},
		);
		t.row(&format!("hecs  light, PreparedQuery, {label}"), s, "");
		let s = measure(
			RUNS,
			ticks,
			|| {
				let st = ps();
				let q = QueryState::<PMover, ()>::new(st.registry());
				(st, q)
			},
			|(st, q), _| {
				for (p, v) in q.borrow_mut(st).iter() {
					integrate(p, v, DT);
				}
			},
		);
		t.row(&format!("port  light, prepared state, {label}"), s, "");
		let s = measure(RUNS, ticks / 4, hs, |e, _| {
			for (p, v, h, st) in e.query_mut::<HThinker>() {
				think(p, v, h, st, DT);
			}
		});
		t.row(
			&format!("hecs  heavy think, query_mut, {label}"),
			s,
			&format!("{:.0} ns per zombie", s.median / f64::from(n)),
		);
		let s = measure(RUNS, ticks / 4, ps, |st, _| {
			for (p, v, h, s2) in st.query_mut_filtered::<PThinker, With<Zombie>>().iter() {
				think(p, v, h, s2, DT);
			}
		});
		t.row(
			&format!("port  heavy think, query_mut, {label}"),
			s,
			&format!("{:.0} ns per zombie", s.median / f64::from(n)),
		);
	}
	let n = 5_300;
	let s = measure(
		RUNS,
		400,
		|| {
			(
				vec![Position::default(); n],
				vec![Velocity { x: 1.0, y: 1.0 }; n],
			)
		},
		|(p, v), _| {
			for (p, v) in p.iter_mut().zip(v.iter()) {
				integrate(p, v, DT);
			}
		},
	);
	t.row("reference: light over two Vecs, 5.3k", s, "no ECS");
}

// --- (b) parallel batched iteration -------------------------------------------------------------------

fn par_light_h(e: &Entities, pool: &ThreadPool, batch: u32) {
	let mut q = e.query::<HMover>();
	let batches: Vec<_> = q.iter_batched(batch).collect();
	pool.install(|| {
		batches.into_par_iter().for_each(|b| {
			for (p, v) in b {
				integrate(p, v, DT);
			}
		})
	});
}

fn par_heavy_h(e: &Entities, pool: &ThreadPool, batch: u32) {
	let mut q = e.query::<HThinker>();
	let batches: Vec<_> = q.iter_batched(batch).collect();
	pool.install(|| {
		batches.into_par_iter().for_each(|b| {
			for (p, v, h, s) in b {
				think(p, v, h, s, DT);
			}
		})
	});
}

fn par_light_p(st: &Store, pool: &ThreadPool, batch: usize) {
	let mut q = st.query::<PMover>();
	let batches: Vec<_> = q.batches(batch).collect();
	pool.install(|| {
		batches
			.into_par_iter()
			.for_each(|c| c.for_each(|(p, v)| integrate(p, v, DT)));
	});
}

fn par_heavy_p(st: &Store, pool: &ThreadPool, batch: usize) {
	let mut q = st.query_filtered::<PThinker, With<Zombie>>();
	let batches: Vec<_> = q.batches(batch).collect();
	pool.install(|| {
		batches
			.into_par_iter()
			.for_each(|c| c.for_each(|(p, v, h, s)| think(p, v, h, s, DT)));
	});
}

fn parallel() {
	let counts = [1usize, 2, 4, 8];
	let pools: Vec<_> = counts.iter().map(|&n| pool(n)).collect();
	let t = Table::new(
		"(b) parallel batched iteration (rayon), per tick",
		"us",
		1e3,
	);
	for (label, spec, ticks) in [
		("5k", Spec::standard(false), 2000),
		("5k tag combinations", Spec::standard(true), 2000),
		("50k", Spec::large(), 200),
	] {
		let batch = if spec.zombies > 10_000 { 1024 } else { 256 };
		let hs = || h_world(&spec);
		let ps = || p_world(&spec);
		for heavy in [false, true] {
			let kernel = if heavy { "heavy" } else { "light" };
			let ticks = if heavy { ticks / 4 } else { ticks };
			for (n, pl) in counts.iter().zip(&pools) {
				let s = measure(RUNS, ticks, hs, |e, _| {
					if heavy {
						par_heavy_h(e, pl, batch as u32)
					} else {
						par_light_h(e, pl, batch as u32)
					}
				});
				t.row(
					&format!("hecs  {kernel} {label}: {n} threads, batch {batch}"),
					s,
					"",
				);
				let s = measure(RUNS, ticks, ps, |st, _| {
					if heavy {
						par_heavy_p(st, pl, batch)
					} else {
						par_light_p(st, pl, batch)
					}
				});
				t.row(
					&format!("port  {kernel} {label}: {n} threads, batch {batch}"),
					s,
					"",
				);
			}
		}
	}
	// A cold pool: one tick every 20 ms.
	let spec = Spec::standard(false);
	let pl = pool(8);
	let s = measure_cold(|| h_world(&spec), |e| par_heavy_h(e, &pl, 256));
	t.row(
		"hecs  heavy 5k, one tick every 20 ms: 8 threads (cold)",
		s,
		"cold",
	);
	let s = measure_cold(|| p_world(&spec), |st| par_heavy_p(st, &pl, 256));
	t.row(
		"port  heavy 5k, one tick every 20 ms: 8 threads (cold)",
		s,
		"cold",
	);
}

// --- (c) tag toggling -----------------------------------------------------------------------------------

struct HChurn {
	e: Entities,
	cmds: Commands,
	marks: Vec<(EntityId, u8, bool)>,
}

struct PChurn {
	st: Store,
	cmds: CommandBuffer,
	marks: Vec<(Entity, u8, bool)>,
}

fn h_toggle(cmds: &mut Commands, id: EntityId, which: u8, present: bool) {
	match (which, present) {
		(0, false) => cmds.add_tag::<Crawling>(id),
		(0, true) => cmds.remove_tag::<Crawling>(id),
		(1, false) => cmds.add_tag::<Stunned>(id),
		(1, true) => cmds.remove_tag::<Stunned>(id),
		(2, false) => cmds.add_tag::<OnFire>(id),
		(2, true) => cmds.remove_tag::<OnFire>(id),
		(_, false) => cmds.add_tag::<Attacking>(id),
		(_, true) => cmds.remove_tag::<Attacking>(id),
	}
}

fn p_toggle_deferred(cmds: &mut CommandBuffer, e: Entity, which: u8, present: bool) {
	match (which, present) {
		(0, false) => cmds.insert(e, Crawling),
		(0, true) => cmds.remove::<Crawling>(e),
		(1, false) => cmds.insert(e, Stunned),
		(1, true) => cmds.remove::<Stunned>(e),
		(2, false) => cmds.insert(e, OnFire),
		(2, true) => cmds.remove::<OnFire>(e),
		(_, false) => cmds.insert(e, Attacking),
		(_, true) => cmds.remove::<Attacking>(e),
	}
}

fn p_toggle_inline(st: &mut Store, e: Entity, which: u8, present: bool) {
	match (which, present) {
		(0, false) => drop(st.insert(e, Crawling)),
		(0, true) => drop(st.remove::<Crawling>(e)),
		(1, false) => drop(st.insert(e, Stunned)),
		(1, true) => drop(st.remove::<Stunned>(e)),
		(2, false) => drop(st.insert(e, OnFire)),
		(2, true) => drop(st.remove::<OnFire>(e)),
		(_, false) => drop(st.insert(e, Attacking)),
		(_, true) => drop(st.remove::<Attacking>(e)),
	}
}

fn tag_churn() {
	let t = Table::new(
		"(c) tag toggling, per tick (decide phase + apply)",
		"us",
		1e3,
	);
	let spec = Spec::standard(false);
	for per_mille in [0u64, 50, 200] {
		let pct = per_mille / 10;
		let toggled = 5_000 * per_mille / 1000;
		let hs = || HChurn {
			e: h_world(&spec),
			cmds: Commands::new(),
			marks: Vec::new(),
		};
		let ps = || PChurn {
			st: p_world(&spec),
			cmds: CommandBuffer::new(),
			marks: Vec::new(),
		};
		let s = measure(RUNS, 100, hs, |c, tick| {
			{
				let mut q = c.e.query::<HTags>();
				for (e, a, b, f, g) in q.iter() {
					if let Some(x) = pick(e.to_bits().get(), tick, per_mille) {
						let which = (x % 4) as u8;
						h_toggle(
							&mut c.cmds,
							EntityId::from_backend(e),
							which,
							[a, b, f, g][which as usize],
						);
					}
				}
			}
			c.e.apply(&mut c.cmds);
		});
		t.row(
			&format!("hecs  {pct}% (~{toggled}/tick): deferred CommandBuffer"),
			s,
			"",
		);
		let s = measure(RUNS, 100, ps, |c, tick| {
			{
				let mut q = c.st.query_filtered::<PTags, With<Zombie>>();
				for (e, a, b, f, g) in q.iter() {
					if let Some(x) = pick(e.to_bits(), tick, per_mille) {
						let which = (x % 4) as u8;
						p_toggle_deferred(&mut c.cmds, e, which, [a, b, f, g][which as usize]);
					}
				}
			}
			c.st.apply(&mut c.cmds);
		});
		t.row(
			&format!("port  {pct}% (~{toggled}/tick): deferred CommandBuffer"),
			s,
			"",
		);
		let s = measure(RUNS, 100, hs, |c, tick| {
			c.marks.clear();
			{
				let mut q = c.e.query::<HTags>();
				for (e, a, b, f, g) in q.iter() {
					if let Some(x) = pick(e.to_bits().get(), tick, per_mille) {
						let which = (x % 4) as u8;
						c.marks.push((
							EntityId::from_backend(e),
							which,
							[a, b, f, g][which as usize],
						));
					}
				}
			}
			for &(id, which, present) in &c.marks {
				let _ = match (which, present) {
					(0, false) => c.e.add_tag::<Crawling>(id),
					(0, true) => c.e.remove_tag::<Crawling>(id).map(drop),
					(1, false) => c.e.add_tag::<Stunned>(id),
					(1, true) => c.e.remove_tag::<Stunned>(id).map(drop),
					(2, false) => c.e.add_tag::<OnFire>(id),
					(2, true) => c.e.remove_tag::<OnFire>(id).map(drop),
					(_, false) => c.e.add_tag::<Attacking>(id),
					(_, true) => c.e.remove_tag::<Attacking>(id).map(drop),
				};
			}
		});
		t.row(&format!("hecs  {pct}%: inline between phases"), s, "");
		let s = measure(RUNS, 100, ps, |c, tick| {
			c.marks.clear();
			{
				let mut q = c.st.query_filtered::<PTags, With<Zombie>>();
				for (e, a, b, f, g) in q.iter() {
					if let Some(x) = pick(e.to_bits(), tick, per_mille) {
						let which = (x % 4) as u8;
						c.marks.push((e, which, [a, b, f, g][which as usize]));
					}
				}
			}
			for &(e, which, present) in &c.marks {
				p_toggle_inline(&mut c.st, e, which, present);
			}
		});
		t.row(&format!("port  {pct}%: inline between phases"), s, "");
	}
}

// --- (d) spawn and despawn churn ------------------------------------------------------------------------

fn spawn_churn() {
	let t = Table::new(
		"(d) spawn and despawn churn, 2% of 5,000 zombies per tick (100 out, 100 in)",
		"us",
		1e3,
	);
	let spec = Spec::standard(false);
	let per_mille = 20;
	struct H {
		e: Entities,
		cmds: Commands,
		rng: Rng,
		ids: Vec<EntityId>,
	}
	struct P {
		st: Store,
		cmds: CommandBuffer,
		rng: Rng,
		ids: Vec<Entity>,
	}
	let hs = || H {
		e: h_world(&spec),
		cmds: Commands::new(),
		rng: Rng::new(99),
		ids: Vec::new(),
	};
	let ps = || P {
		st: p_world(&spec),
		cmds: CommandBuffer::new(),
		rng: Rng::new(99),
		ids: Vec::new(),
	};
	fn h_select(c: &mut H, tick: u32, per_mille: u64) {
		c.ids.clear();
		let mut q = c.e.query::<hecs::With<hecs::Entity, &Zombie>>();
		for e in q.iter() {
			if pick(e.to_bits().get(), tick, per_mille).is_some() {
				c.ids.push(EntityId::from_backend(e));
			}
		}
	}
	fn p_select(c: &mut P, tick: u32, per_mille: u64) {
		c.ids.clear();
		let mut q = c.st.query_filtered::<Entity, With<Zombie>>();
		for e in q.iter() {
			if pick(e.to_bits(), tick, per_mille).is_some() {
				c.ids.push(e);
			}
		}
	}
	let s = measure(RUNS, 100, hs, |c, tick| {
		h_select(c, tick, per_mille);
		for _ in 0..c.ids.len() {
			c.cmds.spawn(random_zombie(&mut c.rng));
		}
		for &id in &c.ids {
			c.cmds.despawn(id);
		}
		c.e.apply(&mut c.cmds);
	});
	t.row("hecs  deferred: Commands spawn + despawn", s, "");
	let s = measure(RUNS, 100, ps, |c, tick| {
		p_select(c, tick, per_mille);
		for _ in 0..c.ids.len() {
			c.cmds.spawn(random_zombie(&mut c.rng).into_parts());
		}
		for &id in &c.ids {
			c.cmds.despawn(id);
		}
		c.st.apply(&mut c.cmds);
	});
	t.row("port  deferred: CommandBuffer spawn + despawn", s, "");
	let s = measure(RUNS, 100, hs, |c, tick| {
		h_select(c, tick, per_mille);
		for &id in &c.ids {
			let _ = c.e.despawn(id);
		}
		for _ in 0..c.ids.len() {
			c.e.spawn(random_zombie(&mut c.rng));
		}
	});
	t.row("hecs  inline: despawn then spawn", s, "");
	let s = measure(RUNS, 100, ps, |c, tick| {
		p_select(c, tick, per_mille);
		for &id in &c.ids {
			c.st.despawn(id);
		}
		for _ in 0..c.ids.len() {
			c.st.spawn(random_zombie(&mut c.rng).into_parts());
		}
	});
	t.row("port  inline: despawn then spawn", s, "");
	let s = measure(RUNS, 100, hs, |c, tick| h_select(c, tick, per_mille));
	t.row("hecs  baseline: selection query only", s, "subtract");
	let s = measure(RUNS, 100, ps, |c, tick| p_select(c, tick, per_mille));
	t.row("port  baseline: selection query only", s, "subtract");
}

// --- (e) random access, (f) handle round trip ------------------------------------------------------------

fn random_access() {
	let t = Table::new(
		"(e) random access by handle, 100,000 lookups",
		"ns per lookup",
		1e5,
	);
	for (label, spec) in [
		("5.3k world", Spec::standard(false)),
		("50k world", Spec::large()),
	] {
		let hb = build(&spec, 3);
		let pb = build_port(&spec, 3);
		let mut rng = Rng::new(5);
		let picks: Vec<usize> = (0..100_000)
			.map(|_| rng.below(hb.zombies.len() as u64) as usize)
			.collect();
		let h_ids: Vec<EntityId> = picks.iter().map(|&i| hb.zombies[i]).collect();
		let p_ids: Vec<Entity> = picks.iter().map(|&i| pb.zombies[i]).collect();
		let mut h_sorted = h_ids.clone();
		h_sorted.sort_by_key(|id| id.to_raw() as u32);
		let mut p_sorted = p_ids.clone();
		p_sorted.sort_by_key(|e| e.index());
		let mut he = hb.entities;
		let mut ps = pb.store;
		let s = measure(
			RUNS,
			1,
			|| (),
			|_, _| {
				for &id in &h_ids {
					if let Ok(h) = he.get_mut::<Health>(id) {
						h.0 += 1.0;
					}
				}
			},
		);
		t.row(&format!("hecs  get_mut::<Health> ({label})"), s, "");
		let s = measure(
			RUNS,
			1,
			|| (),
			|_, _| {
				for &e in &p_ids {
					if let Some(h) = ps.get_mut::<Health>(e) {
						h.0 += 1.0;
					}
				}
			},
		);
		t.row(&format!("port  get_mut::<Health> ({label})"), s, "");
		let s = measure(
			RUNS,
			1,
			|| (),
			|_, _| {
				for &id in &h_sorted {
					if let Ok(h) = he.get_mut::<Health>(id) {
						h.0 += 1.0;
					}
				}
			},
		);
		t.row(
			&format!("hecs  get_mut, handles sorted by slot ({label})"),
			s,
			"",
		);
		let s = measure(
			RUNS,
			1,
			|| (),
			|_, _| {
				for &e in &p_sorted {
					if let Some(h) = ps.get_mut::<Health>(e) {
						h.0 += 1.0;
					}
				}
			},
		);
		t.row(
			&format!("port  get_mut, handles sorted by slot ({label})"),
			s,
			"",
		);
		let s = measure(
			RUNS,
			1,
			|| (),
			|_, _| {
				let mut sum = 0.0;
				for &id in &h_ids {
					if let Ok(h) = he.get::<Health>(id) {
						sum += h.0;
					}
				}
				black_box(sum);
			},
		);
		t.row(
			&format!("hecs  get::<Health> (runtime borrow guard) ({label})"),
			s,
			"",
		);
		let s = measure(
			RUNS,
			1,
			|| (),
			|_, _| {
				let mut sum = 0.0;
				for &e in &p_ids {
					if let Some(h) = ps.get::<Health>(e) {
						sum += h.0;
					}
				}
				black_box(sum);
			},
		);
		t.row(
			&format!("port  get::<Health> (column flag guard) ({label})"),
			s,
			"",
		);
		let raws: Vec<u64> = p_ids.iter().map(|e| e.to_bits()).collect();
		let s = measure(
			RUNS,
			1,
			|| (),
			|_, _| {
				for &raw in &raws {
					if let Some(e) = Entity::from_bits(raw)
						&& let Some(h) = ps.get_mut::<Health>(e)
					{
						h.0 += 1.0;
					}
				}
			},
		);
		t.row(
			&format!("port  u64 -> Entity::from_bits -> get_mut ({label})"),
			s,
			"",
		);
		let hraws: Vec<u64> = h_ids.iter().map(|e| e.to_raw()).collect();
		let s = measure(
			RUNS,
			1,
			|| (),
			|_, _| {
				for &raw in &hraws {
					if let Some(id) = EntityId::from_raw(raw)
						&& let Ok(h) = he.get_mut::<Health>(id)
					{
						h.0 += 1.0;
					}
				}
			},
		);
		t.row(
			&format!("hecs  u64 -> EntityId::from_raw -> get_mut ({label})"),
			s,
			"",
		);
	}
}

fn handle_round_trip() {
	let hb = build(&Spec::standard(false), 3);
	let pb = build_port(&Spec::standard(false), 3);
	let h_all = hb.all;
	let p_all = pb.all;
	let s = measure(
		RUNS,
		1,
		|| h_all.clone(),
		|ids, _| {
			let mut sum = 0u64;
			for _ in 0..20 {
				for id in ids.iter() {
					sum ^= EntityId::from_raw(id.to_raw()).map_or(0, |i| i.to_raw());
				}
			}
			black_box(sum);
		},
	);
	let n = (h_all.len() * 20) as f64;
	println!(
		"\n(f) hecs  to_raw + from_raw round trip: {:.2} ns per round trip",
		s.median / n
	);
	let s = measure(
		RUNS,
		1,
		|| p_all.clone(),
		|ids, _| {
			let mut sum = 0u64;
			for _ in 0..20 {
				for e in ids.iter() {
					sum ^= Entity::from_bits(e.to_bits()).map_or(0, |i| i.to_bits());
				}
			}
			black_box(sum);
		},
	);
	println!(
		"(f) port  to_bits + from_bits round trip: {:.2} ns per round trip",
		s.median / n
	);
}

// --- (g) change reporting -------------------------------------------------------------------------------

fn change_reporting() {
	let t = Table::new(
		"(g) change reporting, 5% of 5.3k entities change per tick (change + report)",
		"us",
		1e3,
	);
	let per_mille = 50;
	let spec = Spec::standard(false);
	struct H {
		e: Option<Entities>,
		set: facade::DirtySet,
		sent: usize,
	}
	let hs = || H {
		e: Some(h_world(&spec)),
		set: facade::DirtySet::new(),
		sent: 0,
	};
	let s = measure(RUNS, 200, hs, |d, tick| {
		let e = d.e.as_mut().expect("world");
		for (en, p) in e.query_mut::<(hecs::Entity, &mut Position)>() {
			if pick(en.to_bits().get(), tick, per_mille).is_some() {
				p.x += 1.0;
			}
		}
	});
	t.row("hecs  no reporting (change step only)", s, "baseline");
	let s = measure(RUNS, 200, hs, |d, tick| {
		let e = d.e.as_mut().expect("world");
		for (en, p) in e.query_mut::<(hecs::Entity, &mut Position)>() {
			if pick(en.to_bits().get(), tick, per_mille).is_some() {
				p.x += 1.0;
				d.set.mark(EntityId::from_backend(en));
			}
		}
		d.sent += d.set.take_live(e).len();
	});
	t.row(
		"hecs  DirtySet (the current design)",
		s,
		"mark in the change step, drain at send",
	);
	let ps = || p_world(&spec);
	let s = measure(RUNS, 200, ps, |st, tick| {
		for (en, p) in st.query_mut::<(Entity, &mut Position)>().iter() {
			if pick(en.to_bits(), tick, per_mille).is_some() {
				p.x += 1.0;
			}
		}
	});
	t.row("port  no reporting (change step only)", s, "baseline");
	// Native: the change step collects the entities, marks them as mutated (explicit), the report is a query.
	struct P {
		st: Store,
		ids: Vec<Entity>,
		sent: usize,
	}
	let pm = || P {
		st: p_world(&spec),
		ids: Vec::new(),
		sent: 0,
	};
	let s = measure(RUNS, 200, pm, |d, tick| {
		d.ids.clear();
		for (en, p) in d.st.query_mut::<(Entity, &mut Position)>().iter() {
			if pick(en.to_bits(), tick, per_mille).is_some() {
				p.x += 1.0;
				d.ids.push(en);
			}
		}
		for &e in &d.ids {
			d.st.mark_mutated::<Position>(e);
		}
		d.sent += d.st.query_filtered::<Entity, Mutated<Position>>().count();
		d.st.cycle_changes(0);
	});
	t.row(
		"port  mark_mutated + Mutated<Position> query + cycle",
		s,
		"native change cursor (explicit marks)",
	);
	let s = measure(RUNS, 200, pm, |d, tick| {
		for (en, p) in d.st.query_mut::<(Entity, &mut Position)>().iter() {
			if pick(en.to_bits(), tick, per_mille).is_some() {
				p.x += 1.0;
			}
		}
		d.sent += d.st.query_filtered::<Entity, Added<Position>>().count();
		d.st.cycle_changes(0);
	});
	t.row(
		"port  idle cost of a change query + cycle (no marks)",
		s,
		"cursor overhead with nothing changed",
	);
}

// --- (k) memory -------------------------------------------------------------------------------------------

fn memory() {
	println!(
		"\n### (k) memory for the 5.3k world (bytes in use after building, counting allocator)\n"
	);
	let spec = Spec::standard(false);
	let before = LIVE.load(Ordering::Relaxed);
	let h = h_world(&spec);
	let after_h = LIVE.load(Ordering::Relaxed);
	drop(h);
	let before_p = LIVE.load(Ordering::Relaxed);
	let p = build_port(&spec, 1);
	let after_p = LIVE.load(Ordering::Relaxed);
	let n = f64::from(spec.zombies + spec.players + spec.animals + spec.vehicles + spec.items);
	println!("| store | bytes | bytes per entity |\n|---|---:|---:|");
	println!(
		"| hecs | {} | {:.1} |",
		after_h - before,
		(after_h - before) as f64 / n
	);
	println!(
		"| port | {} | {:.1} |",
		after_p - before_p,
		(after_p - before_p) as f64 / n
	);
	black_box(p);
	println!(
		"\nThe port keeps 2 readers x (added + mutated) masks per column, so its row is larger by the masks and the 64 KiB page granularity."
	);
}

/// Stock game servers and clients running on the machine (research agents start them): a run with any of
/// them, or with a load average above the core count divided by four, is not a quiet run.
fn game_processes() -> usize {
	std::process::Command::new("pgrep")
		.args(["-fc", "[P]rojectZomboid64|zombie/network/Game[S]erver"])
		.output()
		.ok()
		.and_then(|o| String::from_utf8(o.stdout).ok())
		.and_then(|s| s.trim().parse().ok())
		.unwrap_or(0)
}

fn main() {
	let only = std::env::args().nth(1).unwrap_or_default();
	let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
	let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
	println!(
		"bench_store: hecs 0.11.2 against the ported store, rayon 1.12, logical cores {threads}, load average at start: {}",
		load.trim()
	);
	let groups: [(&str, fn()); 8] = [
		("a", sequential),
		("b", parallel),
		("c", tag_churn),
		("d", spawn_churn),
		("e", random_access),
		("f", handle_round_trip),
		("g", change_reporting),
		("k", memory),
	];
	let start = std::time::Instant::now();
	for (name, g) in groups {
		if !only.is_empty() && !only.contains(name) {
			continue;
		}
		g();
		println!(
			"\n(group {name} finished at +{:.0} s)",
			start.elapsed().as_secs_f64()
		);
	}
	let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
	println!(
		"\nload average at end: {}; stock game processes running: {}",
		load.trim(),
		game_processes()
	);
}
