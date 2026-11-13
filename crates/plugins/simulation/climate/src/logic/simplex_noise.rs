//! The 2D simplex noise of the natural climate (spec calendar-climate C2): S. Gustavson's 2005 form over Ken Perlin's permutation, twelve
//! gradient directions, scaled by 70 so the range is about -1 to 1.

use super::simplex_permutation::PERMUTATION;

const PERMUTATION_SIZE: usize = 256;
const GRADIENT_COUNT: usize = 12;
/// The x and y parts of the twelve gradient directions.
const GRADIENTS: [(f64, f64); GRADIENT_COUNT] = [
	(1.0, 1.0),
	(-1.0, 1.0),
	(1.0, -1.0),
	(-1.0, -1.0),
	(1.0, 0.0),
	(-1.0, 0.0),
	(1.0, 0.0),
	(-1.0, 0.0),
	(0.0, 1.0),
	(0.0, -1.0),
	(0.0, 1.0),
	(0.0, -1.0),
];
/// The output scale that brings the sum of the three corner contributions to about -1 to 1.
const OUTPUT_SCALE: f64 = 70.0;
/// The reach of a corner's influence, squared: a corner counts while its distance squared is under this.
const CORNER_RADIUS_SQUARED: f64 = 0.5;

fn skew_factor() -> f64 {
	0.5 * (3.0_f64.sqrt() - 1.0)
}

fn unskew_factor() -> f64 {
	(3.0 - 3.0_f64.sqrt()) / 6.0
}

fn permuted(index: usize) -> usize {
	usize::from(PERMUTATION[index % PERMUTATION_SIZE])
}

/// The gradient a lattice corner picks.
fn gradient_at(
	column: i64,
	row: i64,
) -> (f64, f64) {
	let column = (column & 255) as usize;
	let row = (row & 255) as usize;
	GRADIENTS[permuted(column + permuted(row)) % GRADIENT_COUNT]
}

/// What one corner adds at the offset `(x, y)` from it.
fn corner_contribution(
	gradient: (f64, f64),
	x: f64,
	y: f64,
) -> f64 {
	let falloff = CORNER_RADIUS_SQUARED - x * x - y * y;
	if falloff < 0.0 {
		return 0.0;
	}
	let squared = falloff * falloff;
	squared * squared * (gradient.0 * x + gradient.1 * y)
}

/// The simplex noise at `(x, y)`.
pub fn simplex_noise(
	x: f64,
	y: f64,
) -> f64 {
	let skew = (x + y) * skew_factor();
	let column = (x + skew).floor();
	let row = (y + skew).floor();
	let unskew = (column + row) * unskew_factor();
	let (x0, y0) = (x - (column - unskew), y - (row - unskew));
	let (step_x, step_y): (i32, i32) = if x0 > y0 {
		(1, 0)
	} else {
		(0, 1)
	};
	let (x1, y1) =
		(x0 - f64::from(step_x) + unskew_factor(), y0 - f64::from(step_y) + unskew_factor());
	let (x2, y2) = (x0 - 1.0 + 2.0 * unskew_factor(), y0 - 1.0 + 2.0 * unskew_factor());
	let (column, row) = (column as i64, row as i64);
	let corners = [
		(gradient_at(column, row), x0, y0),
		(gradient_at(column + i64::from(step_x), row + i64::from(step_y)), x1, y1),
		(gradient_at(column + 1, row + 1), x2, y2),
	];
	let total: f64 =
		corners.iter().map(|&(gradient, cx, cy)| corner_contribution(gradient, cx, cy)).sum();
	OUTPUT_SCALE * total
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_noise_is_zero_on_the_lattice_origin() {
		assert!(simplex_noise(0.0, 0.0).abs() < 1e-12);
	}

	#[test]
	fn the_noise_stays_in_range_over_a_sweep() {
		for step in 0..2000 {
			let value = simplex_noise(f64::from(step) * 0.137 + 2675.0, f64::from(step) / 166.0);
			assert!((-1.05..=1.05).contains(&value), "{value}");
		}
	}

	#[test]
	fn the_noise_is_continuous() {
		let a = simplex_noise(2675.0, 12.3456);
		let b = simplex_noise(2675.0, 12.3457);
		assert!((a - b).abs() < 1e-3);
	}
}
