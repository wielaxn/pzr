//! Systems that take time: work per system against systems per stage against the executor, on the real stage count. Shows where the pool
//! pays and what it costs when it does not.

use crate::setups::{AUTO_8, POOL_1, POOL_2, POOL_8, SERIAL, Setup, apply};
use crate::stats::{Work, group_header, measure, quick, row, spin_iterations_per_microsecond};
use crate::uniform::Uniform;

const STAGES: usize = 13;
const SYSTEMS: [usize; 3] = [1, 4, 16];
const SYSTEMS_QUICK: [usize; 1] = [4];
const WORK: [Work; 5] =
	[Work::Empty, Work::Micros(1), Work::Micros(20), Work::Micros(100), Work::Micros(1000)];
const WORK_QUICK: [Work; 3] = [Work::Empty, Work::Micros(1), Work::Micros(20)];
const SETUPS: [Setup; 5] = [SERIAL, POOL_1, POOL_2, POOL_8, AUTO_8];
const SETUPS_QUICK: [Setup; 4] = [SERIAL, POOL_2, POOL_8, AUTO_8];

pub fn run() {
	let per_microsecond = spin_iterations_per_microsecond();
	group_header(&format!(
		"Work per system x systems per stage x executor ({STAGES} stages, independent systems; spin calibration {per_microsecond:.0} iterations per us)"
	));
	let systems: &[usize] = if quick() {
		&SYSTEMS_QUICK
	} else {
		&SYSTEMS
	};
	let work: &[Work] = if quick() {
		&WORK_QUICK
	} else {
		&WORK
	};
	let setups: &[Setup] = if quick() {
		&SETUPS_QUICK
	} else {
		&SETUPS
	};
	let mut speedups = Vec::new();
	for &k in systems {
		for &w in work {
			let shape = Uniform {
				stages: STAGES,
				per_stage: k,
				iterations: w.iterations(per_microsecond),
			};
			let mut serial_p50 = f64::NAN;
			for &setup in setups {
				let mut runner = shape.runner();
				apply(&mut runner, setup);
				let summary = measure(|| runner.tick(), None);
				row(&format!("{k} systems x {} per stage, {}", w.label(), setup.label), &summary);
				if setup.label == SERIAL.label {
					serial_p50 = summary.p50;
				}
				speedups.push((k, w, setup.label, serial_p50 / summary.p50));
			}
		}
	}
	println!();
	println!(
		"Speed-up over the serial fast path (serial p50 divided by the setup's p50; above 1 the pool pays):"
	);
	println!();
	println!("| systems per stage | work per system | setup | speed-up |");
	println!("|---:|---|---|---:|");
	for (k, w, label, speedup) in speedups.iter().filter(|s| s.2 != SERIAL.label) {
		println!("| {k} | {} | {label} | {speedup:.3} |", w.label());
	}
}
