//! Rust port of eldritch engine (C++) by its author, Apache-2.0 (the scheduler design under test). Throwaway spike.
//!
//! The scheduler benchmarks of ecs.md 11.3 and 11.5 and the go or no-go of 5.7: the single planner against the
//! federated per-plugin graph at the real size (13 stages, 25 plugins, about 500 systems) and the stress size
//! (50 stages, 100 plugins, 2,000 systems), at 1, 2 and 8 threads; handoff chains fused against a merged loop;
//! the cost of waking a pool.
//!
//! Usage: `bench_sched [groups]` with groups from `scdhzp` (default all).

use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use ecs_core_spike::sched::access::Access;
use ecs_core_spike::sched::bitset::BitSet;
use ecs_core_spike::sched::graph::{LocalGraph, NodeDesc};
use ecs_core_spike::sched::kernel::{Form, zombie_app, zombie_hash};
use ecs_core_spike::sched::param::SystemIo;
use ecs_core_spike::sched::synthetic::{Body, SynthConfig, SynthSchedule, build_runner};
use ecs_core_spike::sched::world::World;
use ecs_core_spike::sched::{
	App, ClosureSystem, Executor, Handoff, In, PlanMode, Plugin, PluginCtx, Query, RayonExecutor,
	Res, ResMut, Serial, plan_federated, plan_single,
};

#[derive(Clone, Copy)]
struct Stat {
	median: f64,
	p95: f64,
	min: f64,
	max: f64,
}

fn stat(mut v: Vec<f64>) -> Stat {
	v.sort_by(f64::total_cmp);
	let at = |q: f64| v[((v.len() as f64 - 1.0) * q).round() as usize];
	Stat {
		median: at(0.5),
		p95: at(0.95),
		min: v[0],
		max: v[v.len() - 1],
	}
}

fn us(ns: f64) -> String {
	format!("{:.2}", ns / 1e3)
}

fn row(case: &str, s: Stat, note: &str) {
	println!(
		"| {case} | {} | {} | {} | {} | {note} |",
		us(s.median),
		us(s.p95),
		us(s.min),
		us(s.max)
	);
}

fn header(title: &str, unit: &str) {
	println!("\n### {title}\n");
	println!("| case | median {unit} | p95 | min | max | note |");
	println!("|---|---:|---:|---:|---:|---|");
}

fn serial() -> Arc<dyn Executor> {
	Arc::new(Serial)
}

fn exec_for(threads: usize) -> Arc<dyn Executor> {
	if threads == 1 {
		serial()
	} else {
		Arc::new(RayonExecutor::new(threads))
	}
}

fn time_n<R>(runs: usize, mut f: impl FnMut() -> R) -> Stat {
	let mut v = Vec::with_capacity(runs);
	for _ in 0..runs {
		let t = Instant::now();
		black_box(f());
		v.push(t.elapsed().as_nanos() as f64);
	}
	stat(v)
}

fn mode_name(m: PlanMode) -> &'static str {
	match m {
		PlanMode::Single => "single",
		PlanMode::Federated => "federated",
	}
}

// --- (s) startup: stitch and compile ----------------------------------------------------------------

fn compile_all(specs: &[Vec<Vec<NodeDesc>>], kinds: &BitSet) -> Vec<Vec<LocalGraph>> {
	specs
		.iter()
		.map(|st| {
			st.iter()
				.enumerate()
				.map(|(p, v)| LocalGraph::compile(p as u32, v.clone(), kinds))
				.collect()
		})
		.collect()
}

fn startup() {
	header("(s) startup: planning every stage, per run", "ms");
	// `us` divides nanoseconds by 1e3, so scale by 1e-3 to print milliseconds.
	let ms = |s: Stat| Stat {
		median: s.median * 1e-3,
		p95: s.p95 * 1e-3,
		min: s.min * 1e-3,
		max: s.max * 1e-3,
	};
	for (label, cfg, runs) in [
		(
			"real 13 stages, 25 plugins, 500 systems",
			SynthConfig::real(1),
			21,
		),
		(
			"stress 50 stages, 100 plugins, 2,000 systems",
			SynthConfig::stress(1),
			9,
		),
	] {
		let sched = SynthSchedule::generate(cfg);
		let specs = sched.specs();
		let kinds = sched.kinds();
		let single = time_n(runs, || {
			specs
				.iter()
				.map(|st| {
					let flat: Vec<&NodeDesc> = st.iter().flatten().collect();
					plan_single(&flat, &kinds).expect("plan")
				})
				.collect::<Vec<_>>()
		});
		row(
			&format!("single planner, {label}"),
			ms(single),
			"all stages",
		);
		let local = time_n(runs, || compile_all(&specs, &kinds));
		row(
			&format!("federated: all local compiles, {label}"),
			ms(local),
			"",
		);
		let locals = compile_all(&specs, &kinds);
		let stitch = time_n(runs, || {
			locals
				.iter()
				.map(|l| plan_federated(l, &kinds).expect("plan"))
				.collect::<Vec<_>>()
		});
		row(
			&format!("federated: stitch only, {label}"),
			ms(stitch),
			"master, all stages",
		);
		let both = time_n(runs, || {
			let locals = compile_all(&specs, &kinds);
			locals
				.iter()
				.map(|l| plan_federated(l, &kinds).expect("plan"))
				.collect::<Vec<_>>()
		});
		row(
			&format!("federated: compiles + stitch, {label}"),
			ms(both),
			"gate 1: at most 50 ms",
		);
		// One plugin's recompile: its graph in every stage, then (second row) the re-stitch of the stages it is in.
		let plugins = cfg.plugins;
		let mut one = Vec::new();
		let mut one_and_stitch = Vec::new();
		for p in (0..plugins).step_by((plugins / 10).max(1)) {
			let t = Instant::now();
			let mut new_locals: Vec<LocalGraph> = Vec::new();
			for st in &specs {
				new_locals.push(LocalGraph::compile(p as u32, st[p].clone(), &kinds));
			}
			one.push(t.elapsed().as_nanos() as f64);
			black_box(&new_locals);
			let t = Instant::now();
			for (s, st) in specs.iter().enumerate() {
				if st[p].is_empty() {
					continue;
				}
				let mut l: Vec<LocalGraph> = Vec::new();
				for (q, v) in st.iter().enumerate() {
					l.push(LocalGraph::compile(
						q as u32,
						if q == p { v.clone() } else { Vec::new() },
						&kinds,
					));
				}
				let _ = s;
				black_box(l);
			}
			one_and_stitch.push(t.elapsed().as_nanos() as f64);
		}
		row(
			&format!("federated: recompile of one plugin (local only), {label}"),
			ms(stat(one)),
			"gate 1: at most 5 ms",
		);
		// The re-stitch cost of the stages a plugin is in (other plugins' local graphs reused).
		let mut restitch = Vec::new();
		for p in (0..plugins).step_by((plugins / 10).max(1)) {
			let t = Instant::now();
			for (s, st) in specs.iter().enumerate() {
				if st[p].is_empty() {
					continue;
				}
				black_box(plan_federated(&locals[s], &kinds).expect("plan"));
			}
			restitch.push(t.elapsed().as_nanos() as f64);
		}
		row(
			&format!("federated: re-stitch of the stages one plugin is in, {label}"),
			ms(stat(restitch)),
			"master part of a plugin change",
		);
		let _ = one_and_stitch;
		// The single planner has no local part: any change re-plans the stages touched.
		let mut replan = Vec::new();
		for p in (0..plugins).step_by((plugins / 10).max(1)) {
			let t = Instant::now();
			for st in specs.iter() {
				if st[p].is_empty() {
					continue;
				}
				let flat: Vec<&NodeDesc> = st.iter().flatten().collect();
				black_box(plan_single(&flat, &kinds).expect("plan"));
			}
			replan.push(t.elapsed().as_nanos() as f64);
		}
		row(
			&format!("single: re-plan of the stages one plugin is in, {label}"),
			ms(stat(replan)),
			"",
		);
		// Plan shape.
		let plans: Vec<_> = locals
			.iter()
			.map(|l| plan_federated(l, &kinds).expect("plan"))
			.collect();
		let edges: usize = plans.iter().map(|p| p.edges.len()).sum();
		let waves: usize = plans.iter().map(|p| p.waves.len()).sum();
		let tasks: usize = plans.iter().map(|p| p.tasks.len()).sum();
		println!(
			"|  (shape, {label}) | systems {} | edges {edges} | tasks {tasks} | waves in all stages {waves} | |",
			plans.iter().map(|p| p.n).sum::<usize>()
		);
	}
}

// --- (c) correctness: order equality and the state hash --------------------------------------------------

fn equality() {
	println!(
		"\n### (c) equality: single planner against federated, and the state hash at 1, 2 and 8 threads\n"
	);
	println!(
		"| size | seeds | plans equal (R, edges, tasks, waves) | state hash equal at 1/2/8 threads, both modes (100 ticks) |\n|---|---:|---|---|"
	);
	for (label, make, seeds, ticks) in [
		(
			"real",
			SynthConfig::real as fn(u64) -> SynthConfig,
			5u64,
			100usize,
		),
		(
			"stress",
			SynthConfig::stress as fn(u64) -> SynthConfig,
			2u64,
			100usize,
		),
	] {
		let mut plans_equal = true;
		let mut hash_equal = true;
		for seed in 1..=seeds {
			let sched = Arc::new(SynthSchedule::generate(make(seed)));
			let specs = sched.specs();
			let kinds = sched.kinds();
			for st in &specs {
				let flat: Vec<&NodeDesc> = st.iter().flatten().collect();
				let a = plan_single(&flat, &kinds).expect("plan");
				let locals: Vec<LocalGraph> = st
					.iter()
					.enumerate()
					.map(|(p, v)| LocalGraph::compile(p as u32, v.clone(), &kinds))
					.collect();
				let b = plan_federated(&locals, &kinds).expect("plan");
				plans_equal &= a == b;
			}
			let mut traces: Vec<Vec<u64>> = Vec::new();
			for (mode, threads) in [
				(PlanMode::Single, 1),
				(PlanMode::Federated, 1),
				(PlanMode::Single, 2),
				(PlanMode::Federated, 2),
				(PlanMode::Single, 8),
				(PlanMode::Federated, 8),
			] {
				let mut r = build_runner(&sched, Body::Mix, mode, exec_for(threads), &[]);
				r.force_parallel(threads > 1);
				traces.push(
					(0..ticks)
						.map(|_| {
							r.tick();
							r.world.cells_hash()
						})
						.collect(),
				);
			}
			hash_equal &= traces.iter().all(|t| *t == traces[0]);
		}
		println!("| {label} | {seeds} | {plans_equal} | {hash_equal} |");
	}
}

// --- (d) per-tick overhead ----------------------------------------------------------------------------------

fn tick_times(r: &mut ecs_core_spike::sched::Runner, ticks: usize) -> Stat {
	for _ in 0..30 {
		r.tick();
	}
	let mut v = Vec::with_capacity(ticks);
	for _ in 0..ticks {
		let t = Instant::now();
		r.tick();
		v.push(t.elapsed().as_nanos() as f64);
	}
	stat(v)
}

fn overhead() {
	header("(d) per-tick overhead with empty systems", "us per tick");
	for (label, cfg, ticks) in [
		("real", SynthConfig::real(1), 600),
		("stress", SynthConfig::stress(1), 300),
	] {
		let sched = Arc::new(SynthSchedule::generate(cfg));
		for threads in [1usize, 2, 8] {
			for mode in [PlanMode::Single, PlanMode::Federated] {
				let mut r = build_runner(&sched, Body::Empty, mode, exec_for(threads), &[]);
				let s = tick_times(&mut r, ticks);
				let sync: usize = r.sync_points();
				row(
					&format!("{label}, {threads} threads, {}", mode_name(mode)),
					s,
					&format!("break-even rule on; {sync} sync points if every stage were parallel"),
				);
				if threads > 1 {
					let mut r = build_runner(&sched, Body::Empty, mode, exec_for(threads), &[]);
					r.force_parallel(true);
					let s = tick_times(&mut r, ticks / 3);
					row(
						&format!(
							"{label}, {threads} threads, {}, every stage forced onto the pool",
							mode_name(mode)
						),
						s,
						"prices the pool: not a gate",
					);
				}
			}
		}
	}
	// Real function systems with parameters (fetch cost), 500 registrations.
	for threads in [1usize, 8] {
		for mode in [PlanMode::Single, PlanMode::Federated] {
			let mut r = param_app(500)
				.finish(mode, exec_for(threads))
				.expect("plan");
			let s = tick_times(&mut r, 600);
			row(
				&format!(
					"500 function systems with Res/ResMut/Query parameters, {threads} threads, {}",
					mode_name(mode)
				),
				s,
				"13 stages",
			);
		}
	}
	// 13 empty stages: the boundary with nothing to apply.
	let app = App::new(&[
		"S0", "S1", "S2", "S3", "S4", "S5", "S6", "S7", "S8", "S9", "S10", "S11", "S12",
	]);
	let mut r = app.finish(PlanMode::Federated, serial()).expect("plan");
	let s = tick_times(&mut r, 2000);
	row(
		"13 empty stages (13 boundaries, no systems)",
		s,
		&format!("{} ns per boundary at the median", (s.median / 13.0) as u64),
	);
}

struct Gauge(u64);
struct Other(u64);
#[allow(dead_code)]
struct Comp(u32);
#[allow(dead_code)]
struct CompB(u32);

macro_rules! param_systems {
	($($name:ident),*) => { $(
		fn $name(a: Res<Gauge>, mut b: ResMut<Other>, mut q: Query<&Comp>) { b.0 = b.0.wrapping_add(a.0); black_box(q.count()); }
	)* };
}
param_systems!(pa0, pa1, pa2, pa3);
fn pb0(a: Res<Gauge>, mut q: Query<&mut CompB>) {
	black_box((a.0, q.count()));
}
fn pb1(a: Res<Gauge>, mut q: Query<&Comp>) {
	black_box((a.0, q.count()));
}

struct ParamPlugin {
	index: usize,
	stages: usize,
	per_stage: usize,
}

impl Plugin for ParamPlugin {
	fn name(&self) -> &'static str {
		Box::leak(format!("pp{}", self.index).into_boxed_str())
	}
	fn build(&self, ctx: &mut PluginCtx<'_>) {
		for s in 0..self.stages {
			let stage: &str = Box::leak(format!("S{s}").into_boxed_str());
			for k in 0..self.per_stage {
				let name = format!("p{}.s{s}.{k}", self.index);
				match (self.index + s + k) % 6 {
					0 => drop(ctx.add_system(stage, &name, pa0)),
					1 => drop(ctx.add_system(stage, &name, pa1)),
					2 => drop(ctx.add_system(stage, &name, pa2)),
					3 => drop(ctx.add_system(stage, &name, pa3)),
					4 => drop(ctx.add_system(stage, &name, pb0)),
					_ => drop(ctx.add_system(stage, &name, pb1)),
				}
			}
		}
	}
}

fn param_app(systems: usize) -> App {
	let stages: Vec<&'static str> = (0..13)
		.map(|s| &*Box::leak(format!("S{s}").into_boxed_str()))
		.collect();
	let mut app = App::new(&stages);
	app.world.insert_resource(Gauge(3));
	app.world.insert_resource(Other(0));
	app.world.store.spawn((Comp(1), CompB(2)));
	let plugins = 25;
	let per = systems / (plugins * 13);
	for i in 0..plugins {
		app.add_plugin(&ParamPlugin {
			index: i,
			stages: 13,
			per_stage: per.max(1),
		})
		.expect("plugin");
	}
	app
}

// --- (h) inactive plugin schedules -----------------------------------------------------------------------------

fn inactive() {
	header("(h) 20 inactive plugin schedules, per tick", "us per tick");
	for (label, cfg) in [
		("real", SynthConfig::real(1)),
		("stress", SynthConfig::stress(1)),
	] {
		let full = SynthSchedule::generate(cfg);
		let inactive: Vec<usize> = (0..20).collect();
		let mut without = SynthSchedule::generate(cfg);
		for st in &mut without.systems {
			for &p in &inactive {
				st[p].clear();
			}
			// A consumer whose producer went with its plugin would be a plan error.
			let produced: std::collections::BTreeSet<u32> = st
				.iter()
				.flatten()
				.flat_map(|s| s.produces.iter().copied())
				.collect();
			for s in st.iter_mut().flatten() {
				s.consumes.retain(|c| produced.contains(c));
			}
		}
		let full = Arc::new(full);
		let without = Arc::new(without);
		for mode in [PlanMode::Single, PlanMode::Federated] {
			// Alternate the two builds in several rounds so drift cancels.
			let mut with_flags = Vec::new();
			let mut removed = Vec::new();
			for _ in 0..7 {
				let mut a = build_runner(&full, Body::Empty, mode, serial(), &inactive);
				let mut b = build_runner(&without, Body::Empty, mode, serial(), &[]);
				with_flags.push(tick_times(&mut a, 500).median);
				removed.push(tick_times(&mut b, 500).median);
			}
			let (a, b) = (stat(with_flags), stat(removed));
			row(
				&format!(
					"{label}, {}: 20 plugins present but inactive",
					mode_name(mode)
				),
				a,
				"median of 7 rounds of median ticks",
			);
			row(
				&format!("{label}, {}: the same 20 plugins absent", mode_name(mode)),
				b,
				"",
			);
			println!(
				"|  (cost of the inactive schedules, {label}, {}) | {} | | | | gate 3: at most 5 us |",
				mode_name(mode),
				us(a.median - b.median)
			);
		}
	}
}

// --- (z) handoff chains: fused against a merged loop -----------------------------------------------------------

fn zombies() {
	header(
		"(z) the zombie rule at 5,000 zombies: merged loop, four handoff systems, batched pipeline",
		"us per tick",
	);
	for threads in [1usize, 2, 8] {
		for (form, name) in [
			(Form::Merged, "merged loop"),
			(
				Form::Chain,
				"four systems, handoff by slots (whole-set passes)",
			),
			(
				Form::Pipeline,
				"batched pipeline (four kernels per 256 rows)",
			),
		] {
			let mut r = zombie_app(form, 5000)
				.finish(PlanMode::Federated, exec_for(threads))
				.expect("plan");
			let mut v = Vec::new();
			for _ in 0..20 {
				r.tick();
			}
			for _ in 0..200 {
				let t = Instant::now();
				r.tick();
				v.push(t.elapsed().as_nanos() as f64);
			}
			let h = zombie_hash(&r.world);
			row(
				&format!("{threads} threads, {name}"),
				stat(v),
				&format!("hash {h:016x}"),
			);
		}
	}
}

// --- (p) many tiny systems, dead chain, pool wake ---------------------------------------------------------------

struct ChainPlugin {
	lanes: usize,
	len: usize,
	records: usize,
	fused_merged: bool,
	work: u32,
}

fn bump(v: &mut Vec<u32>, work: u32) {
	for x in v.iter_mut() {
		*x = x.wrapping_add(1);
	}
	for _ in 0..work {
		black_box(v.len());
	}
}

impl Plugin for ChainPlugin {
	fn name(&self) -> &'static str {
		"chain"
	}
	fn build(&self, ctx: &mut PluginCtx<'_>) {
		for lane in 0..self.lanes {
			self.build_lane(ctx, lane);
		}
	}
}

impl ChainPlugin {
	fn build_lane(&self, ctx: &mut PluginCtx<'_>, lane: usize) {
		let base = 1000u32 + lane as u32 * 200;
		let (len, records, work) = (self.len, self.records, self.work);
		if self.fused_merged {
			let mut data: Vec<u32> = vec![0; records];
			ctx.add_boxed(
				"S",
				Box::new(ClosureSystem {
					name: format!("merged{lane}"),
					access: Access::default(),
					io: SystemIo::default(),
					body: Box::new(move |_w: &World| {
						for _ in 0..len {
							bump(&mut data, work);
						}
					}),
				}),
			);
			return;
		}
		let slots: Vec<Arc<Mutex<Vec<u32>>>> =
			(0..len).map(|_| Arc::new(Mutex::new(Vec::new()))).collect();
		for i in 0..len {
			let mut access = Access::default();
			let mut io = SystemIo::default();
			if i > 0 {
				access.read_channel(base + i as u32 - 1);
				io.consumes.push(base + i as u32 - 1);
			}
			access.write_channel(base + i as u32);
			io.produces.push(base + i as u32);
			let input = (i > 0).then(|| slots[i - 1].clone());
			let output = slots[i].clone();
			ctx.add_boxed(
				"S",
				Box::new(ClosureSystem {
					name: format!("lane{lane}.link{i}"),
					access,
					io,
					body: Box::new(move |_w: &World| {
						let mut v = match &input {
							Some(s) => std::mem::take(&mut *s.lock().expect("slot")),
							None => vec![0; records],
						};
						bump(&mut v, work);
						*output.lock().expect("slot") = v;
					}),
				}),
			);
		}
	}
}

fn chain_runner(
	len: usize,
	records: usize,
	merged: bool,
	work: u32,
	fuse: bool,
	threads: usize,
) -> ecs_core_spike::sched::Runner {
	let mut app = App::new(&["S"]);
	app.fuse = fuse;
	app.world.reserve_channels(4000);
	app.add_plugin(&ChainPlugin {
		lanes: 1,
		len,
		records,
		fused_merged: merged,
		work,
	})
	.expect("plugin");
	app.finish(PlanMode::Federated, exec_for(threads))
		.expect("plan")
}

/// Two independent chains side by side: without fusion every link is a wave of two tasks, so the pool is woken
/// once per link; with fusion the stage is one wave of two tasks.
fn chain_lanes() {
	header(
		"(p4) two independent chains of 11 systems side by side (pool forced), per tick",
		"us per tick",
	);
	let build = |fuse: bool, threads: usize| {
		let mut app = App::new(&["S"]);
		app.fuse = fuse;
		app.world.reserve_channels(4000);
		app.add_plugin(&ChainPlugin {
			lanes: 2,
			len: 11,
			records: 0,
			fused_merged: false,
			work: 0,
		})
		.expect("plugin");
		let mut r = app
			.finish(PlanMode::Federated, exec_for(threads))
			.expect("plan");
		r.force_parallel(threads > 1);
		r
	};
	let mut r = build(true, 1);
	row("serial executor", tick_times(&mut r, 2000), "");
	for threads in [2usize, 8] {
		let mut r = build(false, threads);
		let waves = r.stages[0].plan.waves.len();
		row(
			&format!("{threads} threads, no fusion"),
			tick_times(&mut r, 600),
			&format!("{waves} waves"),
		);
		let mut r = build(true, threads);
		let waves = r.stages[0].plan.waves.len();
		row(
			&format!("{threads} threads, with fusion"),
			tick_times(&mut r, 600),
			&format!("{waves} wave, 2 tasks"),
		);
	}
}

fn tiny_systems() {
	header(
		"(p1) many tiny systems: chains of k systems, a handoff of m records, per tick",
		"us per tick",
	);
	for records in [0usize, 100, 5000] {
		for len in [1usize, 4, 16, 64] {
			let mut base = chain_runner(len, records, true, 0, true, 1);
			let merged = tick_times(&mut base, 800);
			row(
				&format!("k={len}, m={records}: one merged function"),
				merged,
				"",
			);
			let mut serial_chain = chain_runner(len, records, false, 0, true, 1);
			let s = tick_times(&mut serial_chain, 800);
			let per = (s.median - merged.median) / len as f64;
			row(
				&format!("k={len}, m={records}: separate systems, serial executor (fused chain)"),
				s,
				&format!("{:.0} ns per system over merged", per),
			);
			for threads in [2usize, 8] {
				let mut unfused = chain_runner(len, records, false, 0, false, threads);
				unfused.force_parallel(true);
				let s = tick_times(&mut unfused, 300);
				row(
					&format!(
						"k={len}, m={records}: waves without fusion, {threads} threads (pool forced)"
					),
					s,
					&format!("{len} waves"),
				);
				let mut fused = chain_runner(len, records, false, 0, true, threads);
				fused.force_parallel(true);
				let s = tick_times(&mut fused, 300);
				row(
					&format!(
						"k={len}, m={records}: waves with fusion, {threads} threads (pool forced)"
					),
					s,
					"1 task",
				);
			}
		}
	}
}

#[derive(Default)]
struct Link<const N: usize>(Vec<u32>);
impl<const N: usize> Handoff for Link<N> {
	fn clear(&mut self) {
		self.0.clear();
	}
	fn is_empty(&self) -> bool {
		self.0.is_empty()
	}
}
fn head() -> Link<0> {
	Link(vec![])
}
fn link<const A: usize, const B: usize>(_i: In<Link<A>>) -> Link<B> {
	Link(vec![1])
}

struct DeadChain;
impl Plugin for DeadChain {
	fn name(&self) -> &'static str {
		"dead"
	}
	fn build(&self, ctx: &mut PluginCtx<'_>) {
		ctx.add_system("S", "head", head);
		ctx.add_system_skipping::<_, Link<0>>("S", "l1", link::<0, 1>);
		ctx.add_system_skipping::<_, Link<1>>("S", "l2", link::<1, 2>);
		ctx.add_system_skipping::<_, Link<2>>("S", "l3", link::<2, 3>);
		ctx.add_system_skipping::<_, Link<3>>("S", "l4", link::<3, 4>);
		ctx.add_system_skipping::<_, Link<4>>("S", "l5", link::<4, 5>);
		ctx.add_system_skipping::<_, Link<5>>("S", "l6", link::<5, 6>);
		ctx.add_system_skipping::<_, Link<6>>("S", "l7", link::<6, 7>);
		ctx.add_system_skipping::<_, Link<7>>("S", "l8", link::<7, 8>);
		ctx.add_system_skipping::<_, Link<8>>("S", "l9", link::<8, 9>);
		ctx.add_system_skipping::<_, Link<9>>("S", "l10", link::<9, 10>);
	}
}

struct EmptyOne;
impl Plugin for EmptyOne {
	fn name(&self) -> &'static str {
		"empty"
	}
	fn build(&self, ctx: &mut PluginCtx<'_>) {
		ctx.add_system("S", "head", head);
	}
}

fn dead_chain() {
	header(
		"(p2) a dead chain of 11 systems (empty first handoff, skip_if_empty), per tick",
		"us per tick",
	);
	let mut app = App::new(&["S"]);
	app.add_plugin(&DeadChain).expect("plugin");
	let mut r = app.finish(PlanMode::Federated, serial()).expect("plan");
	let dead = tick_times(&mut r, 3000);
	let mut app = App::new(&["S"]);
	app.add_plugin(&EmptyOne).expect("plugin");
	let mut r = app.finish(PlanMode::Federated, serial()).expect("plan");
	let one = tick_times(&mut r, 3000);
	row(
		"11 systems, all but the first skipped",
		dead,
		"gate: at most 0.5 us",
	);
	row("1 system (the head only)", one, "");
	println!(
		"|  (cost of the 10 skipped systems) | {} | | | | per system {:.0} ns |",
		us(dead.median - one.median),
		(dead.median - one.median) / 10.0
	);
}

fn pool_wake() {
	header(
		"(p3) waking the pool: one run_tasks call of n empty tasks",
		"us per call",
	);
	for threads in [2usize, 8] {
		let e = RayonExecutor::new(threads);
		let counter = AtomicU64::new(0);
		for n in [2usize, threads, 4 * threads] {
			let hot = time_n(2000, || {
				e.run_tasks(n, &|_| {
					counter.fetch_add(1, Ordering::Relaxed);
				})
			});
			row(
				&format!("{threads} threads, {n} tasks, hot (back to back)"),
				hot,
				"",
			);
			let mut cold = Vec::new();
			for _ in 0..30 {
				std::thread::sleep(std::time::Duration::from_millis(16));
				let t = Instant::now();
				e.run_tasks(n, &|_| {
					counter.fetch_add(1, Ordering::Relaxed);
				});
				cold.push(t.elapsed().as_nanos() as f64);
			}
			row(
				&format!("{threads} threads, {n} tasks, cold (16 ms sleep before)"),
				stat(cold),
				"",
			);
		}
	}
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
	let load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
	println!(
		"bench_sched: rayon 1.12, logical cores {}, load average at start: {}",
		std::thread::available_parallelism().map_or(1, |n| n.get()),
		load.trim()
	);
	let groups: [(&str, fn()); 9] = [
		("s", startup),
		("c", equality),
		("d", overhead),
		("h", inactive),
		("z", zombies),
		("p", tiny_systems),
		("q", dead_chain),
		("y", chain_lanes),
		("w", pool_wake),
	];
	let start = Instant::now();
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
