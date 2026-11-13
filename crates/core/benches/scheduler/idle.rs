//! Idle ticks: stages per tick against systems per stage, with empty systems that touch nothing in common. The price of the scheduler
//! itself: dispatch of a system, the boundary of a stage and, on the pool, the barrier.

use crate::setups::{AUTO_8, POOL_8, SERIAL, Setup, apply};
use crate::stats::{Gates, group_header, measure, quick, row};
use crate::uniform::Uniform;

const STAGES: [usize; 5] = [1, 13, 24, 50, 100];
const STAGES_QUICK: [usize; 3] = [1, 13, 100];
const SYSTEMS: [usize; 4] = [0, 1, 4, 16];
const SYSTEMS_QUICK: [usize; 3] = [0, 1, 4];

/// The stage list of the real game and the systems per stage the plan calls plausible (docs/design/ecs.md 11.3).
pub const REAL_STAGES: usize = 13;
pub const REAL_SYSTEMS_PER_STAGE: usize = 4;
/// A boundary with nothing to apply costs at most this much (nanoseconds).
const BOUNDARY_LIMIT_NS: f64 = 200.0;

fn tick_p50_ns(
	shape: Uniform,
	setup: Setup,
	label: &str,
) -> f64 {
	let mut runner = shape.runner();
	apply(&mut runner, setup);
	let summary = measure(|| runner.tick(), None);
	row(label, &summary);
	summary.p50
}

pub fn run(gates: &mut Gates) {
	group_header("Idle ticks: stages per tick x systems per stage (empty, independent systems)");
	let stages: &[usize] = if quick() {
		&STAGES_QUICK
	} else {
		&STAGES
	};
	let systems: &[usize] = if quick() {
		&SYSTEMS_QUICK
	} else {
		&SYSTEMS
	};
	let mut boundary_ns = None;
	for setup in [SERIAL, POOL_8, AUTO_8] {
		for &s in stages {
			for &k in systems {
				let shape = Uniform {
					stages: s,
					per_stage: k,
					iterations: 0,
				};
				let p50 = tick_p50_ns(
					shape,
					setup,
					&format!("{}: {s} stages x {k} systems", setup.label),
				);
				if setup.label == SERIAL.label && s == 100 && k == 1 {
					boundary_ns = Some(p50 / s as f64);
				}
			}
		}
	}
	if let Some(per_boundary) = boundary_ns {
		gates.at_most_ns(
			"boundary with nothing to apply, serial (100 stages x 1 empty system, per stage; includes the system's own dispatch)",
			per_boundary,
			BOUNDARY_LIMIT_NS,
		);
	}
}
