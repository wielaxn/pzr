//! Planning: the startup (build the plugins, compile the local graphs, stitch), one plugin's recompile, the federated graph against a
//! single planner (the same nodes as one local graph), the plans' equality, the state hash at 1, 2 and 8 threads, and the price of plugin
//! schedules that are switched off (docs/design/ecs.md 11.3, the go or no-go of the federated graph).

use std::hint::black_box;
use std::sync::Arc;
use std::time::Instant;

use pz_entities::{Access, ClosureSystem};
use pz_entities::{
	LocalGraph, NodeDesc, Plugin, PluginCtx, PluginKey, Runner, StageId, StagePlan, SystemIo,
	plan_federated,
};

use crate::idle::REAL_STAGES;
use crate::real_schedule::plausible_config;
use crate::setups::{AUTO_8, POOL_2, POOL_8, SERIAL, Setup, apply};
use crate::stats::{Gates, Summary, group_header, measure, quick, row};
use crate::synthetic::{
	Body, Cells, SynthConfig, SynthSchedule, build_app, build_runner, cells_hash, new_cells,
};

/// Startup, stitch and compile together, at most (nanoseconds): the real count.
const STARTUP_LIMIT_NS: f64 = 50e6;
/// One plugin's recompile, at most (nanoseconds).
const RECOMPILE_LIMIT_NS: f64 = 5e6;
/// Twenty plugin schedules that are switched off cost at most this much together (nanoseconds).
const INACTIVE_LIMIT_NS: f64 = 5_000.0;
pub const INACTIVE_PLUGINS: usize = 20;
pub const INACTIVE_SYSTEMS_PER_PLUGIN: usize = 4;
const STATE_TICKS: usize = 50;
const PLAN_ROUNDS: usize = 30;
const PLAN_ROUNDS_QUICK: usize = 5;

type Specs = Vec<Vec<Vec<NodeDesc>>>;

fn compile_all(specs: Specs) -> Vec<Vec<LocalGraph>> {
	specs.into_iter().map(|stage| stage.into_iter().map(LocalGraph::compile).collect()).collect()
}

fn stitch_all(locals: &[Vec<LocalGraph>]) -> Vec<StagePlan> {
	locals.iter().map(|stage| plan_federated(stage).expect("the plan is valid")).collect()
}

/// The same nodes as one local graph per stage: the single planner.
fn single_plan_all(specs: Specs) -> Vec<StagePlan> {
	specs
		.into_iter()
		.map(|stage| {
			let nodes: Vec<NodeDesc> = stage.into_iter().flatten().collect();
			plan_federated(&[LocalGraph::compile(nodes)]).expect("the plan is valid")
		})
		.collect()
}

fn timed<T>(work: impl FnOnce() -> T) -> (T, f64) {
	let started = Instant::now();
	let value = work();
	(value, started.elapsed().as_nanos() as f64)
}

/// The times, in nanoseconds, of the phases of planning one schedule, one round per sample.
pub struct PlanTimes {
	pub compile: Vec<f64>,
	pub stitch: Vec<f64>,
	pub single: Vec<f64>,
	pub recompile: Vec<f64>,
}

pub fn plan_rounds(schedule: &SynthSchedule) -> PlanTimes {
	let rounds = if quick() {
		PLAN_ROUNDS_QUICK
	} else {
		PLAN_ROUNDS
	};
	let plugin = schedule.config.plugins / 2;
	let mut times = PlanTimes {
		compile: Vec::new(),
		stitch: Vec::new(),
		single: Vec::new(),
		recompile: Vec::new(),
	};
	let mut locals = compile_all(schedule.specs());
	for _ in 0..rounds {
		let specs = schedule.specs();
		let (compiled, compile) = timed(|| compile_all(specs));
		let (plans, stitch) = timed(|| stitch_all(&compiled));
		black_box(plans);
		let single_specs = schedule.specs();
		let (single, single_time) = timed(|| single_plan_all(single_specs));
		black_box(single);
		let fresh: Vec<Vec<NodeDesc>> =
			schedule.specs().into_iter().map(|mut stage| stage.swap_remove(plugin)).collect();
		let ((), recompile) = timed(|| {
			for (stage, nodes) in locals.iter_mut().zip(fresh) {
				stage[plugin] = LocalGraph::compile(nodes);
			}
			black_box(stitch_all(&locals));
		});
		times.compile.push(compile);
		times.stitch.push(stitch);
		times.single.push(single_time);
		times.recompile.push(recompile);
	}
	times
}

fn plans_equal(schedule: &SynthSchedule) -> (usize, usize) {
	let federated = stitch_all(&compile_all(schedule.specs()));
	let single = single_plan_all(schedule.specs());
	let equal = federated.iter().zip(&single).filter(|(a, b)| a == b).count();
	(equal, federated.len())
}

fn state_hash(
	schedule: &Arc<SynthSchedule>,
	setup: Setup,
) -> u64 {
	let cells = new_cells(schedule.cell_count());
	let mut runner = build_runner(schedule, Body::Mix, &cells);
	apply(&mut runner, setup);
	for _ in 0..STATE_TICKS {
		runner.tick();
	}
	cells_hash(&cells)
}

fn startup(
	label: &str,
	schedule: &Arc<SynthSchedule>,
) -> Summary {
	let cells = new_cells(schedule.cell_count());
	let summary = measure(
		|| {
			black_box(
				build_app(schedule, Body::Empty, &cells).finish().expect("the plan is valid"),
			);
		},
		None,
	);
	row(&format!("{label}: App::finish (build plugins, compile, stitch, fuse)"), &summary);
	summary
}

fn phase_rows(
	label: &str,
	times: PlanTimes,
) -> (Summary, Summary, Summary, Summary) {
	let summaries = (
		Summary::from_samples(times.compile, 1),
		Summary::from_samples(times.stitch, 1),
		Summary::from_samples(times.single, 1),
		Summary::from_samples(times.recompile, 1),
	);
	row(&format!("{label}: compile every local graph"), &summaries.0);
	row(&format!("{label}: stitch every stage (federated master)"), &summaries.1);
	row(
		&format!("{label}: single planner, compile and plan every stage as one graph"),
		&summaries.2,
	);
	row(
		&format!(
			"{label}: one plugin's recompile (its graphs in every stage) and restitch of every stage"
		),
		&summaries.3,
	);
	summaries
}

pub fn run(gates: &mut Gates) {
	group_header(
		"Planning: startup, stitch, one plugin's recompile, federated against the single planner",
	);
	let sizes = [("real", SynthConfig::real(1)), ("stress", SynthConfig::stress(1))];
	for (name, config) in sizes {
		if quick() && name == "stress" {
			continue;
		}
		let schedule = Arc::new(SynthSchedule::generate(config));
		let finish = startup(name, &schedule);
		let (compile, stitch, _single, recompile) = phase_rows(name, plan_rounds(&schedule));
		let (equal, stages) = plans_equal(&schedule);
		if name == "real" {
			gates.at_most_ns(
				"federated startup at the real count: compile and stitch every stage",
				compile.p50 + stitch.p50,
				STARTUP_LIMIT_NS,
			);
			gates.at_most_ns(
				"federated startup at the real count: whole App::finish",
				finish.p50,
				STARTUP_LIMIT_NS,
			);
			gates.at_most_ns(
				"one plugin's recompile at the real count (its graphs and the restitch of every stage)",
				recompile.p50,
				RECOMPILE_LIMIT_NS,
			);
		}
		gates.check(
			&format!("federated plan equal to the single planner's (order R, edges, waves, tasks), {name}: the tick overhead is then the single planner's, inside 20% or 15 us"),
			format!("{equal} of {stages} stages equal"),
			"all stages equal, so the tick cost and the state are the single planner's",
			equal == stages,
		);
	}
	state_hash_gate(gates);
	inactive_gate(gates);
}

fn state_hash_gate(gates: &mut Gates) {
	let schedule = Arc::new(SynthSchedule::generate(SynthConfig::real(1)));
	let setups = [SERIAL, POOL_2, POOL_8, AUTO_8];
	let hashes: Vec<u64> = setups.iter().map(|&setup| state_hash(&schedule, setup)).collect();
	let pass = hashes.windows(2).all(|pair| pair[0] == pair[1]);
	gates.check(
		"state hash equal at 1, 2 and 8 threads (real schedule, mixing bodies, 50 ticks)",
		hashes.iter().map(|h| format!("{h:016x}")).collect::<Vec<_>>().join(" "),
		"all equal",
		pass,
	);
}

/// A plugin whose systems never run: a run condition that is false.
struct InactivePlugin {
	index: usize,
}

impl Plugin for InactivePlugin {
	fn key(&self) -> PluginKey {
		PluginKey::numbered::<Self>(self.index as u32)
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		for k in 0..INACTIVE_SYSTEMS_PER_PLUGIN {
			let mut access = Access::default();
			access.write_component(1_000 + (self.index * INACTIVE_SYSTEMS_PER_PLUGIN + k) as u32);
			let system = ClosureSystem {
				name: format!("inactive{}.{k}", self.index),
				access,
				io: SystemIo::default(),
				body: Box::new(|_| {}),
			};
			ctx.add_boxed(StageId(0), Box::new(system)).run_if(|_| false);
		}
	}
}

/// The schedule with `INACTIVE_PLUGINS` plugins added whose systems never run.
pub fn runner_with_inactive_plugins(
	schedule: &Arc<SynthSchedule>,
	cells: &Cells,
) -> Runner {
	let mut app = build_app(schedule, Body::Empty, cells);
	for index in 0..INACTIVE_PLUGINS {
		app.add_plugin(InactivePlugin {
			index,
		});
	}
	app.finish().expect("the plan is valid")
}

fn inactive_gate(gates: &mut Gates) {
	let schedule = Arc::new(SynthSchedule::generate(plausible_config()));
	let cells = new_cells(schedule.cell_count());
	let mut base = build_runner(&schedule, Body::Empty, &cells);
	let mut with_inactive = runner_with_inactive_plugins(&schedule, &cells);
	let without = measure(|| base.tick(), None);
	let with = measure(|| with_inactive.tick(), None);
	row(&format!("{REAL_STAGES} stages x 4 systems, no inactive plugin"), &without);
	row(
		&format!(
			"same and {INACTIVE_PLUGINS} inactive plugins of {INACTIVE_SYSTEMS_PER_PLUGIN} systems (run condition false) in stage 0"
		),
		&with,
	);
	gates.at_most_ns(
		&format!(
			"{INACTIVE_PLUGINS} inactive plugin schedules together (tick with them minus tick without, p50)"
		),
		(with.p50 - without.p50).max(0.0),
		INACTIVE_LIMIT_NS,
	);
}
