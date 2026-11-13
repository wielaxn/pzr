//! Partial Rust port of the author's own engine (C++).
//!
//! The scheduler benchmark: the spike's synthetic ticks (spikes/ecs-core/results/2026-11-06/bench_sched_run*.txt,
//! groups s and d) on this crate. Rows, medians in microseconds. Run: `cargo bench -p pz-entities --manifest-path
//! crates/Cargo.toml --bench tick`. Spike medians for comparison: real 4.31 to 4.38 us per tick with empty systems (stress
//! 18.5 to 19.1), 500 function systems with parameters 20.4 us, planning 0.35 ms (stress 1.95 ms). The grid with quantiles and the
//! gates of docs/design/ecs.md 11.3 are in the `scheduler` target next to this one.

use std::hint::black_box;
use std::sync::Arc;
use std::time::Instant;

use pz_entities::{
	Access, App, ClosureSystem, Executor, LocalGraph, Plugin, PluginCtx, PluginKey, Query, Res,
	ResMut, Runner, StageId, SystemIo, plan_federated,
};

#[path = "../tests/support/synthetic.rs"]
mod synthetic;

use synthetic::{Body, SynthConfig, SynthSchedule, build_runner, new_cells};

/// `--quick` (or `PZ_BENCH_QUICK=1`): a tenth of the ticks and rounds, for a run of a few seconds.
fn scaled(count: usize) -> usize {
	let quick =
		std::env::args().any(|a| a == "--quick") || std::env::var_os("PZ_BENCH_QUICK").is_some();
	if quick {
		(count / 10).max(3)
	} else {
		count
	}
}

fn median(mut v: Vec<f64>) -> f64 {
	v.sort_by(|a, b| a.partial_cmp(b).expect("no NaN"));
	v[v.len() / 2]
}

fn tick_us(
	runner: &mut Runner,
	ticks: usize,
) -> f64 {
	let ticks = scaled(ticks);
	for _ in 0..30 {
		runner.tick();
	}
	let mut times = Vec::with_capacity(ticks);
	for _ in 0..ticks {
		let t = Instant::now();
		runner.tick();
		times.push(t.elapsed().as_nanos() as f64 / 1000.0);
	}
	median(times)
}

fn planning_ms(
	schedule: &SynthSchedule,
	rounds: usize,
) -> f64 {
	let times = (0..scaled(rounds))
		.map(|_| {
			let specs = schedule.specs();
			let t = Instant::now();
			for stage in specs {
				let locals: Vec<LocalGraph> = stage.into_iter().map(LocalGraph::compile).collect();
				black_box(plan_federated(&locals).expect("plan"));
			}
			t.elapsed().as_nanos() as f64 / 1e6
		})
		.collect();
	median(times)
}

struct Gauge(u64);
struct Other(u64);
struct Comp(#[allow(dead_code)] u32);
struct CompB(#[allow(dead_code)] u32);

macro_rules! param_systems {
	($($name:ident),*) => { $(
		fn $name(a: Res<Gauge>, mut b: ResMut<Other>, mut q: Query<&Comp>) {
			b.0 = b.0.wrapping_add(a.0);
			black_box(q.iter().count());
		}
	)* };
}
param_systems!(pa0, pa1, pa2, pa3);

fn pb0(
	a: Res<Gauge>,
	mut q: Query<&mut CompB>,
) {
	black_box((a.0, q.iter().count()));
}

fn pb1(
	a: Res<Gauge>,
	mut q: Query<&Comp>,
) {
	black_box((a.0, q.iter().count()));
}

struct ParamPlugin {
	index: usize,
	stages: Vec<StageId>,
	per_stage: usize,
}

impl Plugin for ParamPlugin {
	fn key(&self) -> PluginKey {
		PluginKey::numbered::<Self>(self.index as u32)
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		for (s, &stage) in self.stages.iter().enumerate() {
			for k in 0..self.per_stage {
				let name = format!("p{}.s{s}.{k}", self.index);
				match (self.index + s + k) % 6 {
					0 => {
						ctx.add_system(stage, pa0).named(&name);
					}
					1 => {
						ctx.add_system(stage, pa1).named(&name);
					}
					2 => {
						ctx.add_system(stage, pa2).named(&name);
					}
					3 => {
						ctx.add_system(stage, pa3).named(&name);
					}
					4 => {
						ctx.add_system(stage, pb0).named(&name);
					}
					_ => {
						ctx.add_system(stage, pb1).named(&name);
					}
				}
			}
		}
	}
}

fn param_runner(systems: usize) -> Runner {
	let stages: Vec<StageId> = (0..13).map(StageId).collect();
	let mut app = App::new(&stages);
	app.resources.insert(Gauge(3));
	app.resources.insert(Other(0));
	app.world.spawn((Comp(1), CompB(2)));
	let plugins = 25;
	for index in 0..plugins {
		let per_stage = (systems / (plugins * 13)).max(1);
		app.add_plugin(ParamPlugin {
			index,
			stages: stages.clone(),
			per_stage,
		});
	}
	app.finish().expect("plan")
}

/// Independent chains of single-purpose systems, each handing a value to the next through its own channel.
struct ChainPlugin {
	chains: u32,
	links: u32,
	spin: u32,
}

impl Plugin for ChainPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		for chain in 0..self.chains {
			for link in 0..self.links {
				let channel = chain * self.links + link;
				let mut access = Access::default();
				let mut io = SystemIo::default();
				access.write_channel(channel);
				io.produces.push(channel);
				if link > 0 {
					access.read_channel(channel - 1);
					io.consumes.push(channel - 1);
				}
				let spin = self.spin;
				let system = ClosureSystem {
					name: format!("chain{chain}.link{link}"),
					access,
					io,
					body: Box::new(move |_| {
						let mut x = 1u64;
						for _ in 0..spin {
							x = black_box(
								x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1),
							);
						}
						black_box(x);
					}),
				};
				ctx.add_boxed(StageId(0), Box::new(system));
			}
		}
	}
}

fn chain_runner(
	chains: u32,
	links: u32,
	spin: u32,
) -> Runner {
	let mut app = App::new(&[StageId(0)]);
	app.add_plugin(ChainPlugin {
		chains,
		links,
		spin,
	});
	app.finish().expect("plan")
}

fn chain_row(
	label: &str,
	chains: u32,
	links: u32,
	spin: u32,
	ticks: usize,
) {
	let setups: [(&str, Executor, usize, bool); 7] = [
		("serial fast path", Executor::Serial, 1, true),
		("pool, 2 threads, no fusion", Executor::Pool, 2, false),
		("pool, 2 threads, fused", Executor::Pool, 2, true),
		("pool, 8 threads, no fusion", Executor::Pool, 8, false),
		("pool, 8 threads, fused", Executor::Pool, 8, true),
		("auto, 8 threads", Executor::Auto, 8, true),
		("auto, 2 threads", Executor::Auto, 2, true),
	];
	for (name, executor, threads, fuse) in setups {
		let mut runner = chain_runner(chains, links, spin);
		runner.set_threads(threads);
		runner.set_fusion(fuse);
		runner.set_executor(executor);
		row(&format!("{label}: {name}"), tick_us(&mut runner, ticks), "us");
	}
}

fn row(
	label: &str,
	value: f64,
	unit: &str,
) {
	println!("| {label} | {value:.2} {unit} |");
}

fn main() {
	println!("| case | median |");
	println!("|---|---:|");
	for (label, cfg, ticks) in [
		("real 13 stages, 25 plugins, 500 systems", SynthConfig::real(1), 600),
		("stress 50 stages, 100 plugins, 2,000 systems", SynthConfig::stress(1), 300),
	] {
		let schedule = Arc::new(SynthSchedule::generate(cfg));
		row(&format!("federated plan, all stages, {label}"), planning_ms(&schedule, 50), "ms");
		let cells = new_cells(schedule.cell_count());
		let mut runner = build_runner(&schedule, Body::Empty, &cells);
		row(
			&format!("tick, empty systems, serial fast path, {label}"),
			tick_us(&mut runner, ticks),
			"us",
		);
		let mut runner = build_runner(&schedule, Body::Empty, &cells);
		let mut times = Vec::new();
		for _ in 0..scaled(ticks) {
			let t = Instant::now();
			runner.tick_by_waves();
			times.push(t.elapsed().as_nanos() as f64 / 1000.0);
		}
		row(
			&format!("tick, empty systems, wave order on one thread, {label}"),
			median(times),
			"us",
		);
	}
	for (label, cfg, ticks) in [
		("real 500 systems", SynthConfig::real(1), 300),
		("stress 2,000 systems", SynthConfig::stress(1), 200),
	] {
		let schedule = Arc::new(SynthSchedule::generate(cfg));
		let cells = new_cells(schedule.cell_count());
		for (name, executor, threads) in [
			("auto, 8 threads", Executor::Auto, 8),
			("pool forced, 2 threads", Executor::Pool, 2),
			("pool forced, 8 threads", Executor::Pool, 8),
		] {
			let mut runner = build_runner(&schedule, Body::Empty, &cells);
			runner.set_threads(threads);
			runner.set_executor(executor);
			row(
				&format!("tick, empty systems, {label}: {name}"),
				tick_us(&mut runner, ticks),
				"us",
			);
		}
	}
	chain_row("2 chains of 11 empty systems", 2, 11, 0, 400);
	chain_row("8 chains of 4 systems of about 20 us", 8, 4, 20_000, 40);
	chain_row("2 chains of 11 systems of about 2 us", 2, 11, 2_000, 100);
	let mut runner = param_runner(500);
	row(
		"tick, 325 function systems with Res/ResMut/Query parameters, 13 stages (25 plugins x 13 stages x 1)",
		tick_us(&mut runner, 600),
		"us",
	);
	let stages: Vec<StageId> = (0..13).map(StageId).collect();
	let mut runner = App::new(&stages).finish().expect("plan");
	row("tick, 13 empty stages", tick_us(&mut runner, 2000), "us");
}
