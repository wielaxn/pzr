//! The comparison groups. Each builds the same workload for pz-entities and for bevy_ecs and prints one row per setup. `Mode::Single` is
//! pz-entities' serial fast path against bevy's single-threaded executor; `Mode::Multi(n)` is pz-entities' pool (every stage on it, and
//! the automatic choice) with `n` workers against bevy's multi-threaded executor with `n` workers.

use std::hint::black_box;
use std::sync::Arc;
use std::time::Instant;

use pz_entities::{Executor, Runner};

use crate::chains::chain_app;
use crate::commands as bevy_commands;
use crate::compare;
use crate::fusion::chain_runner;
use crate::generated_schedule::{empty_generated_app, generated_app, ready_app};
use crate::idle::REAL_STAGES;
use crate::inactive::add_inactive_systems;
use crate::param_systems;
use crate::planning::{plan_rounds, runner_with_inactive_plugins};
use crate::real_schedule::plausible_config;
use crate::schedule_set::{Bevy, BevyApp};
use crate::setups::{SERIAL, Setup, apply};
use crate::stats::{Summary, Work, measure, quick, spin_iterations_per_microsecond};
use crate::synthetic::{Body, SynthConfig, SynthSchedule, build_app, build_runner, new_cells};
use crate::uniform::Uniform;
use crate::uniform_schedule::ready_uniform_app;

#[derive(Clone, Copy)]
pub enum Mode {
	Single,
	Multi(usize),
}

impl Mode {
	fn bevy(self) -> Bevy {
		match self {
			Mode::Single => Bevy::SingleThreaded,
			Mode::Multi(_) => Bevy::MultiThreaded,
		}
	}

	/// The ways pz-entities is run in this mode.
	fn ours(self) -> Vec<Setup> {
		let pool = |label, threads, executor| Setup {
			label,
			executor,
			threads,
		};
		match self {
			Mode::Single => vec![SERIAL],
			Mode::Multi(1) => vec![
				pool("pz pool 1 thread", 1, Executor::Pool),
				pool("pz auto 1 thread", 1, Executor::Auto),
			],
			Mode::Multi(2) => vec![
				pool("pz pool 2 threads", 2, Executor::Pool),
				pool("pz auto 2 threads", 2, Executor::Auto),
			],
			Mode::Multi(n) => vec![
				pool("pz pool 8 threads", n, Executor::Pool),
				pool("pz auto 8 threads", n, Executor::Auto),
			],
		}
	}

	fn title(self) -> String {
		match self {
			Mode::Single => {
				"one thread: pz-entities serial fast path against bevy single-threaded executor"
					.to_owned()
			}
			Mode::Multi(n) => format!(
				"{n} worker threads: pz-entities pool and auto against bevy multi-threaded executor"
			),
		}
	}
}

/// Measures the bevy app once and each way of running ours against it, and prints the rows.
fn compare_ticks(
	label: &str,
	mode: Mode,
	mut ours: impl FnMut() -> Runner,
	mut bevy: impl FnMut() -> BevyApp,
) {
	let mut bevy_app = bevy();
	let bevy_summary = measure(|| bevy_app.tick(), None);
	for setup in mode.ours() {
		let mut runner = ours();
		apply(&mut runner, setup);
		let ours_summary = measure(|| runner.tick(), None);
		compare::row(&format!("{label} [{}]", setup.label), &ours_summary, &bevy_summary);
	}
}

pub fn tick_overhead(mode: Mode) {
	compare::header(&format!("Tick overhead with empty systems, {}", mode.title()));
	let shapes = [
		("13 stages x 4 systems", plausible_config()),
		("real: 13 stages, 25 plugins, 500 systems", SynthConfig::real(1)),
		("stress: 50 stages, 100 plugins, 2,000 systems", SynthConfig::stress(1)),
	];
	for (name, config) in shapes {
		if quick() && name.starts_with("stress") {
			continue;
		}
		let schedule = Arc::new(SynthSchedule::generate(config));
		let cells = new_cells(schedule.cell_count());
		compare_ticks(
			name,
			mode,
			|| build_runner(&schedule, Body::Empty, &cells),
			|| ready_app(&schedule, Body::Empty, mode.bevy()),
		);
	}
}

pub fn parameter_systems(mode: Mode) {
	compare::header(&format!(
		"500 function systems with Res, ResMut and Query parameters in 13 stages, {}",
		mode.title()
	));
	compare_ticks("500 function systems", mode, param_systems::our_runner, || {
		param_systems::bevy_app(mode.bevy())
	});
}

pub fn independent_work(mode: Mode) {
	let per_microsecond = spin_iterations_per_microsecond();
	compare::header(&format!("Independent systems with work, 13 stages, {}", mode.title()));
	let (systems, works): (&[usize], &[Work]) = if quick() {
		(&[4], &[Work::Empty, Work::Micros(20)])
	} else {
		(&[4, 16], &[Work::Empty, Work::Micros(1), Work::Micros(20), Work::Micros(100)])
	};
	for &k in systems {
		for &work in works {
			let shape = Uniform {
				stages: REAL_STAGES,
				per_stage: k,
				iterations: work.iterations(per_microsecond),
			};
			compare_ticks(
				&format!("{k} systems x {} per stage", work.label()),
				mode,
				|| shape.runner(),
				|| ready_uniform_app(shape, mode.bevy()),
			);
		}
	}
}

pub fn real_with_work(mode: Mode) {
	let per_microsecond = spin_iterations_per_microsecond();
	compare::header(&format!(
		"Real-shaped schedule (500 systems, conflicts, sets, handoffs) with work per system, {}",
		mode.title()
	));
	let schedule = Arc::new(SynthSchedule::generate(SynthConfig::real(1)));
	let cells = new_cells(schedule.cell_count());
	let works: &[Work] = if quick() {
		&[Work::Micros(1)]
	} else {
		&[Work::Micros(1), Work::Micros(20)]
	};
	for &work in works {
		let body = Body::Spin(work.iterations(per_microsecond));
		compare_ticks(
			&format!("{} per system", work.label()),
			mode,
			|| build_runner(&schedule, body, &cells),
			|| ready_app(&schedule, body, mode.bevy()),
		);
	}
}

pub fn chains(mode: Mode) {
	let per_microsecond = spin_iterations_per_microsecond();
	compare::header(&format!("Chains of systems that run one after the other, {}", mode.title()));
	let shapes: [(u32, u32, Work); 3] =
		[(1, 11, Work::Empty), (1, 64, Work::Empty), (8, 4, Work::Micros(20))];
	for (chains, links, work) in shapes {
		let iterations = work.iterations(per_microsecond);
		compare_ticks(
			&format!("{chains} chains of {links} systems, {} per system", work.label()),
			mode,
			|| chain_runner(chains, links, iterations, false),
			|| chain_app(chains, links, iterations, false, mode.bevy()),
		);
	}
}

pub fn commands(mode: Mode) {
	compare::header(&format!("Commands applied at the end of a stage, {}", mode.title()));
	let loads: &[usize] = if quick() {
		&[0, 1000]
	} else {
		&[0, 10, 1000]
	};
	for &load in loads {
		compare_ticks(
			&format!("13 stages, {load} overwrites recorded in each"),
			mode,
			|| crate::scheduler_commands::insert_runner(load),
			|| bevy_commands::insert_app(crate::scheduler_commands::STAGES, load, mode.bevy()),
		);
	}
	for &load in loads {
		compare_ticks(
			&format!("{load} spawns in stage 0, {load} despawns in stage 1"),
			mode,
			|| crate::scheduler_commands::spawn_runner(load),
			|| bevy_commands::spawn_app(load, mode.bevy()),
		);
	}
}

const PLUGIN_ROUNDS: usize = 20;
const PLUGIN_ROUNDS_QUICK: usize = 4;

/// Startup and the rebuild after adding one plugin (one thread; the executor does not take part).
pub fn build_cost() {
	compare::header("Building the schedule: startup, and adding one plugin to a built schedule");
	for (name, config) in [("real", SynthConfig::real(1)), ("stress", SynthConfig::stress(1))] {
		if quick() && name == "stress" {
			continue;
		}
		let schedule = Arc::new(SynthSchedule::generate(config));
		let cells = new_cells(schedule.cell_count());
		let ours = measure(
			|| {
				drop(black_box(
					build_app(&schedule, Body::Empty, &cells).finish().expect("the plan is valid"),
				))
			},
			None,
		);
		let bevy = measure(
			|| {
				let mut generated = generated_app(&schedule, Body::Empty, Bevy::SingleThreaded);
				generated.app.initialize();
				black_box(generated);
			},
			None,
		);
		compare::row(
			&format!("{name}: startup (build every plugin or system, plan every stage)"),
			&ours,
			&bevy,
		);
		if name == "real" {
			one_plugin_added(&schedule, &ours);
		}
	}
}

fn one_plugin_added(
	schedule: &Arc<SynthSchedule>,
	full_finish: &Summary,
) {
	let rounds = if quick() {
		PLUGIN_ROUNDS_QUICK
	} else {
		PLUGIN_ROUNDS
	};
	let plugin = schedule.config.plugins / 2;
	let mut samples = Vec::new();
	for _ in 0..rounds {
		let mut generated = empty_generated_app(schedule, Bevy::SingleThreaded);
		for other in (0..schedule.config.plugins).filter(|&p| p != plugin) {
			generated.add_plugin(schedule, other, Body::Empty);
		}
		generated.app.initialize();
		let started = Instant::now();
		generated.add_plugin(schedule, plugin, Body::Empty);
		generated.app.initialize();
		samples.push(started.elapsed().as_nanos() as f64);
	}
	let bevy = Summary::from_samples(samples, 1);
	let incremental = Summary::from_samples(plan_rounds(schedule).recompile, 1);
	compare::row(
		"real: add one plugin (about 20 systems) after the first build: pz recompiles its graphs and restitches; bevy rebuilds every schedule",
		&incremental,
		&bevy,
	);
	compare::row(
		"real: add one plugin after the first build: pz builds everything again (App::finish; the app has no other way)",
		full_finish,
		&bevy,
	);
}

/// What systems that never run cost per tick: the tick with them minus the tick without.
pub fn inactive_systems() {
	compare::header(
		"80 systems that never run (a false run condition; pz: 20 plugins of 4 systems), one thread",
	);
	let schedule = Arc::new(SynthSchedule::generate(plausible_config()));
	let cells = new_cells(schedule.cell_count());
	let mut base = build_runner(&schedule, Body::Empty, &cells);
	let mut with = runner_with_inactive_plugins(&schedule, &cells);
	let ours_without = measure(|| base.tick(), None);
	let ours_with = measure(|| with.tick(), None);
	let mut bevy_base = ready_app(&schedule, Body::Empty, Bevy::SingleThreaded);
	let mut generated = generated_app(&schedule, Body::Empty, Bevy::SingleThreaded);
	add_inactive_systems(&mut generated);
	generated.app.initialize();
	generated.app.tick();
	let mut bevy_with = generated.app;
	let bevy_without = measure(|| bevy_base.tick(), None);
	let bevy_with_summary = measure(|| bevy_with.tick(), None);
	compare::row("13 stages x 4 systems, without them", &ours_without, &bevy_without);
	compare::row("13 stages x 4 systems, with them", &ours_with, &bevy_with_summary);
	compare::delta_row(
		"cost of the 80 inactive systems (p50 with minus p50 without)",
		(ours_with.p50 - ours_without.p50).max(0.0),
		(bevy_with_summary.p50 - bevy_without.p50).max(0.0),
	);
}
