//! Generated schedules of the real shape (13 stages, 25 plugins, about 500 systems, random declared access, ordering sets and handoffs)
//! and of the stress shape (50, 100, 2,000), plus the plausible stage list of the plan (13 stages of 4 systems): the tick overhead with
//! empty systems, and the speed-up when the systems take time.

use std::sync::Arc;

use crate::idle::{REAL_STAGES, REAL_SYSTEMS_PER_STAGE};
use crate::setups::{AUTO_8, POOL_2, POOL_8, SERIAL, Setup, apply};
use crate::stats::{
	Gates, Work, group_header, measure, quick, row, spin_iterations_per_microsecond,
};
use crate::synthetic::{Body, SynthConfig, SynthSchedule, build_runner, new_cells};

/// The tick overhead of empty systems, at most (nanoseconds): one thread, and eight.
pub const OVERHEAD_LIMIT_ONE_THREAD_NS: f64 = 100_000.0;
pub const OVERHEAD_LIMIT_EIGHT_THREADS_NS: f64 = 200_000.0;
const SEED: u64 = 1;

/// 13 stages with 4 systems each, in 13 plugins.
pub fn plausible_config() -> SynthConfig {
	SynthConfig {
		stages: REAL_STAGES,
		plugins: REAL_STAGES,
		systems: REAL_STAGES * REAL_SYSTEMS_PER_STAGE,
		..SynthConfig::real(SEED)
	}
}

fn shapes() -> Vec<(&'static str, SynthConfig)> {
	vec![
		("13 stages x 4 systems", plausible_config()),
		("real: 13 stages, 25 plugins, 500 systems", SynthConfig::real(SEED)),
		("stress: 50 stages, 100 plugins, 2,000 systems", SynthConfig::stress(SEED)),
	]
}

/// p50 of a tick of this schedule on this setup, in nanoseconds; prints the row.
fn tick_row(
	label: &str,
	schedule: &Arc<SynthSchedule>,
	body: Body,
	setup: Setup,
) -> f64 {
	let cells = new_cells(schedule.cell_count());
	let mut runner = build_runner(schedule, body, &cells);
	apply(&mut runner, setup);
	let summary = measure(|| runner.tick(), None);
	row(&format!("{label}, {}", setup.label), &summary);
	summary.p50
}

pub fn run(gates: &mut Gates) {
	group_header("Real-shaped and stress schedules, empty systems");
	let setups: &[Setup] = &[SERIAL, POOL_2, POOL_8, AUTO_8];
	for (name, config) in shapes() {
		if quick() && name.starts_with("stress") {
			continue;
		}
		let schedule = Arc::new(SynthSchedule::generate(config));
		let mut serial = f64::NAN;
		let mut auto_8 = f64::NAN;
		let mut pool_8 = f64::NAN;
		for &setup in setups {
			let p50 = tick_row(name, &schedule, Body::Empty, setup);
			match setup.label {
				l if l == SERIAL.label => serial = p50,
				l if l == AUTO_8.label => auto_8 = p50,
				l if l == POOL_8.label => pool_8 = p50,
				_ => {}
			}
		}
		let cells = new_cells(schedule.cell_count());
		let mut runner = build_runner(&schedule, Body::Empty, &cells);
		row(&format!("{name}, waves on one thread"), &measure(|| runner.tick_by_waves(), None));
		if name.starts_with("stress") {
			continue;
		}
		gates.at_most_ns(
			&format!("tick overhead, empty systems, {name}, 1 thread (serial)"),
			serial,
			OVERHEAD_LIMIT_ONE_THREAD_NS,
		);
		gates.at_most_ns(
			&format!("tick overhead, empty systems, {name}, 8 threads (auto)"),
			auto_8,
			OVERHEAD_LIMIT_EIGHT_THREADS_NS,
		);
		gates.at_most_ns(
			&format!(
				"tick overhead, empty systems, {name}, 8 threads (every stage forced to the pool)"
			),
			pool_8,
			OVERHEAD_LIMIT_EIGHT_THREADS_NS,
		);
	}
}

/// The real schedule with systems that take time: how much of the work the plan lets run side by side.
pub fn run_with_work() {
	let per_microsecond = spin_iterations_per_microsecond();
	group_header("Real-shaped schedule (500 systems) with work per system");
	let schedule = Arc::new(SynthSchedule::generate(SynthConfig::real(SEED)));
	let works: &[Work] = if quick() {
		&[Work::Micros(1)]
	} else {
		&[Work::Micros(1), Work::Micros(20)]
	};
	for &work in works {
		let body = Body::Spin(work.iterations(per_microsecond));
		for &setup in &[SERIAL, POOL_2, POOL_8, AUTO_8] {
			tick_row(&format!("{} per system", work.label()), &schedule, body, setup);
		}
	}
}
