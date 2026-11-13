//! The break-even: how much serial work a stage needs before sending it to the pool pays (docs/design/ecs.md 11.3: expected 50 to 100 us).
//! One stage of four independent systems whose total work is swept; the break-even is the smallest total at which the pool's p50 is below
//! the serial p50.

use crate::setups::{AUTO_8, POOL_2, POOL_8, SERIAL, Setup, apply};
use crate::stats::{Gates, group_header, measure, quick, row, spin_iterations_per_microsecond};
use crate::uniform::Uniform;

const SYSTEMS: usize = 4;
/// Serial work of the stage, in microseconds.
const TOTALS: [u32; 8] = [2, 5, 10, 20, 40, 80, 160, 320];
const TOTALS_QUICK: [u32; 5] = [5, 20, 40, 80, 160];
/// The upper end of the expected range; a break-even above it fails the gate.
const BREAK_EVEN_LIMIT_US: u32 = 100;
/// The pool must win by this factor to count (below it the difference is noise).
const WIN_MARGIN: f64 = 0.97;

fn p50_ns(
	total_us: u32,
	setup: Setup,
	per_microsecond: f64,
) -> f64 {
	let iterations = (f64::from(total_us) * per_microsecond / SYSTEMS as f64).round() as u64;
	let mut runner = Uniform {
		stages: 1,
		per_stage: SYSTEMS,
		iterations,
	}
	.runner();
	apply(&mut runner, setup);
	let summary = measure(|| runner.tick(), None);
	row(&format!("{total_us} us of serial work in one stage, {}", setup.label), &summary);
	summary.p50
}

/// The smallest total from which the pool wins at every larger total of the sweep: one lucky sample of a wake-up does not count.
fn lasting_win(
	totals: &[u32],
	serial: &[f64],
	pooled: &[f64],
) -> Option<u32> {
	let wins = |i: usize| pooled[i] < serial[i] * WIN_MARGIN;
	let first_of_last_run = (0..totals.len()).rev().take_while(|&i| wins(i)).last()?;
	Some(totals[first_of_last_run])
}

pub fn run(gates: &mut Gates) {
	let per_microsecond = spin_iterations_per_microsecond();
	group_header(&format!(
		"Break-even: one stage of {SYSTEMS} independent systems, total serial work swept"
	));
	let totals: &[u32] = if quick() {
		&TOTALS_QUICK
	} else {
		&TOTALS
	};
	let serial: Vec<f64> = totals.iter().map(|&t| p50_ns(t, SERIAL, per_microsecond)).collect();
	for setup in [POOL_2, POOL_8, AUTO_8] {
		let pooled: Vec<f64> = totals.iter().map(|&t| p50_ns(t, setup, per_microsecond)).collect();
		let win = lasting_win(totals, &serial, &pooled);
		let value =
			win.map_or("no lasting win in the swept range".to_owned(), |us| format!("{us} us"));
		gates.check(
			&format!("break-even of the pool ({}): smallest serial work per stage from which it beats the serial path at every larger size", setup.label),
			value,
			&format!("at most {BREAK_EVEN_LIMIT_US} us (the plan expects 50 to 100)"),
			win.is_some_and(|us| us <= BREAK_EVEN_LIMIT_US),
		);
	}
}
