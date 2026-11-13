//! The pool hot (ticks back to back) and cold (a 16 ms sleep between ticks, as a 60 Hz loop leaves the worker threads idle).

use crate::setups::{POOL_2, POOL_8, SERIAL, Setup, apply};
use crate::stats::{
	COLD_PAUSE, Work, group_header, measure, quick, row, spin_iterations_per_microsecond,
};
use crate::uniform::Uniform;

const STAGES: usize = 13;
const SYSTEMS: usize = 4;
const WORK: [Work; 3] = [Work::Empty, Work::Micros(20), Work::Micros(100)];
const WORK_QUICK: [Work; 2] = [Work::Empty, Work::Micros(20)];

pub fn run() {
	let per_microsecond = spin_iterations_per_microsecond();
	group_header(&format!(
		"Pool hot and cold ({STAGES} stages x {SYSTEMS} independent systems; cold = {} ms sleep before each sample)",
		COLD_PAUSE.as_millis()
	));
	let work: &[Work] = if quick() {
		&WORK_QUICK
	} else {
		&WORK
	};
	for &w in work {
		let shape = Uniform {
			stages: STAGES,
			per_stage: SYSTEMS,
			iterations: w.iterations(per_microsecond),
		};
		for setup in [SERIAL, POOL_2, POOL_8] {
			measure_both(shape, setup, &w.label());
		}
	}
}

fn measure_both(
	shape: Uniform,
	setup: Setup,
	work: &str,
) {
	let mut runner = shape.runner();
	apply(&mut runner, setup);
	row(&format!("{work} per system, {}, hot", setup.label), &measure(|| runner.tick(), None));
	row(
		&format!("{work} per system, {}, cold", setup.label),
		&measure(|| runner.tick(), Some(COLD_PAUSE)),
	);
}
