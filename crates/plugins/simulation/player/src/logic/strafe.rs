//! The strafe while aiming: the variable the strafe clips are scaled by, the move direction in the body's frame the clips are blended by,
//! and the speed over the ground at each angle between the move and the facing (spec player-locomotion PL-A2, PL-A3; client-rates G5).

use std::sync::OnceLock;

/// PL-A2: the Nimble level adds a tenth to this each level, up to the cap.
const BASE_GAIN: f32 = 0.9;
const GAIN_PER_NIMBLE_LEVEL: f32 = 0.1;
const GAIN_CAP: f32 = 1.5;
/// PL-A2: the walk or run variable is scaled by this and capped at 1.
const VARIABLE_SCALE: f32 = 2.5;
/// PL-A2: the least the gain times the capped variable gives.
const LEAST_GAIN: f32 = 0.48;
/// PL-A2: the whole is multiplied by this.
const CLIP_SCALE: f32 = 0.8;

/// PL-A2: the strafe variable, from the Nimble level and the walk variable (the run variable when the run key is down), which the strafe
/// clips' speed scale reads. `0.72` for a healthy shod player with no Nimble (the golden's `StrafeSpeed` in every aim stretch).
pub fn strafe_speed_variable(
	nimble_level: u8,
	speed_variable: f32,
) -> f32 {
	let gain = (BASE_GAIN + f32::from(nimble_level) * GAIN_PER_NIMBLE_LEVEL).min(GAIN_CAP);
	(gain * (VARIABLE_SCALE * speed_variable).min(1.0)).max(LEAST_GAIN) * CLIP_SCALE
}

/// The strafe variable of the player the speeds below were measured with: the walk variable above 0.4 and no Nimble.
pub const MEASURED_STRAFE_VARIABLE: f32 = 0.72;

/// The move direction in the frame of the body, as the strafe clips are blended by it: `(across, ahead)`, the sine and cosine of the angle
/// from the body angle to the move direction. Across is positive to the body's right (towards south as the angle grows). Measured:
/// the golden's `DeltaX` and `DeltaY` in every aim stretch (for a key direction -45 degrees and a body angle -28.45 degrees: -0.285 and 0.959).
pub fn strafe_deltas(
	move_direction: (f64, f64),
	body_angle: f64,
) -> (f32, f32) {
	let off = move_direction.1.atan2(move_direction.0) - body_angle;
	(off.sin() as f32, off.cos() as f32)
}

/// The speeds over the ground in squares a second at the strafe variable 0.72, by the angle between the key direction and the body angle
/// (0 toward the facing, 180 away from it, either side): the table `spec/data/aim-speed-by-angle.tsv`, which holds what the stock's aiming
/// grid measured at each whole degree it met (player-aiming AIM-S6). It is the travel of the strafe clips seen through the stock's
/// 1/1024-tile places, and an app with the animation plugin does not read it: the clips give the step there. A row added to the file is
/// used at once; the angles between the rows are straight lines between them.
const SPEED_TABLE: &str = include_str!("../../../../../../spec/data/aim-speed-by-angle.tsv");

/// The rows of [`SPEED_TABLE`]: `(degrees, squares a second)` in ascending order of the angle. Read once.
fn speed_rows() -> &'static [(f64, f64)] {
	static ROWS: OnceLock<Vec<(f64, f64)>> = OnceLock::new();
	ROWS.get_or_init(|| parse_speed_rows(SPEED_TABLE))
}

/// The rows of a strafe speed table: tab separated, a header line, the angle and the speed first. The rows are sorted by angle; a table
/// with fewer than two rows has no speeds and panics, as a table in the repository that is not one is a build error to be seen at once.
fn parse_speed_rows(table: &str) -> Vec<(f64, f64)> {
	let mut rows: Vec<(f64, f64)> = table
		.lines()
		.skip(1)
		.filter(|line| !line.trim().is_empty())
		.map(|line| {
			let mut columns = line.split('\t');
			let mut number = |name: &str| {
				columns
					.next()
					.and_then(|text| text.trim().parse::<f64>().ok())
					.unwrap_or_else(|| panic!("aim-speed-by-angle.tsv: no {name} in {line:?}"))
			};
			(number("angle"), number("speed"))
		})
		.collect();
	rows.sort_by(|a, b| a.0.total_cmp(&b.0));
	assert!(rows.len() >= 2, "aim-speed-by-angle.tsv holds fewer than two rows");
	rows
}

/// Player-aiming AIM-S6: the steady speed over the ground of a strafe whose move direction is `(across, ahead)` in the body's frame (the sine
/// and cosine of [`strafe_deltas`]), for the strafe variable `variable`. The speed is the clips' travel, which the variable scales
/// (the node's speed scale is `StrafeSpeed`), so a larger or smaller variable scales every row.
pub fn strafe_ground_speed(
	across: f32,
	ahead: f32,
	variable: f32,
) -> f64 {
	let degrees = f64::from(across.abs()).atan2(f64::from(ahead)).to_degrees();
	speed_at(degrees) * f64::from(variable / MEASURED_STRAFE_VARIABLE)
}

/// The measured speed at `degrees` off the facing, 0 to 180, between the rows of the table (straight lines; beyond the first and last
/// rows the nearest row's speed).
fn speed_at(degrees: f64) -> f64 {
	speed_in(speed_rows(), degrees)
}

fn speed_in(
	rows: &[(f64, f64)],
	degrees: f64,
) -> f64 {
	for pair in rows.windows(2) {
		let (from, to) = (pair[0], pair[1]);
		if degrees <= to.0 {
			if degrees <= from.0 {
				return from.1;
			}
			let share = (degrees - from.0) / (to.0 - from.0);
			return from.1 + share * (to.1 - from.1);
		}
	}
	rows[rows.len() - 1].1
}

#[cfg(test)]
mod tests {
	use super::*;

	fn speed_for_key(
		key_degrees: f64,
		body_degrees: f64,
	) -> f64 {
		let key = key_degrees.to_radians();
		let (across, ahead) = strafe_deltas((key.cos(), key.sin()), body_degrees.to_radians());
		strafe_ground_speed(across, ahead, MEASURED_STRAFE_VARIABLE)
	}

	fn within_percent(
		got: f64,
		want: f64,
		percent: f64,
	) -> bool {
		(got - want).abs() / want * 100.0 <= percent
	}

	/// PL-A2: a walk variable of 0.65 or 0.5 (every aim stretch's) gives 0.72; Nimble raises it to the cap; a heavy load lowers it to the floor.
	#[test]
	fn the_strafe_variable_follows_the_formula() {
		assert!((strafe_speed_variable(0, 0.65) - 0.72).abs() < 1e-6);
		assert!((strafe_speed_variable(0, 0.5) - 0.72).abs() < 1e-6);
		assert!((strafe_speed_variable(3, 0.8) - 1.0 * 0.8 * 1.2).abs() < 1e-6, "0.9 + 0.3");
		assert!((strafe_speed_variable(10, 0.8) - 1.5 * 0.8).abs() < 1e-6, "capped at 1.5");
		assert!((strafe_speed_variable(0, 0.3) - 0.9 * 0.75 * 0.8).abs() < 1e-6, "2.5 * 0.3");
		assert!(
			(strafe_speed_variable(0, 0.2) - 0.48 * 0.8).abs() < 1e-6,
			"0.9 * 0.5 is under the floor"
		);
		assert!((strafe_speed_variable(0, -0.079) - 0.48 * 0.8).abs() < 1e-6, "the floor");
	}

	/// The golden: key direction -45 degrees, body angle -28.45 degrees gave DeltaX -0.2848 and DeltaY 0.9586; the screen-up facing and
	/// the key to its right gave 1 and 0.
	#[test]
	fn the_deltas_are_the_move_direction_in_the_bodys_frame() {
		let key = (-45.0_f64).to_radians();
		let (across, ahead) = strafe_deltas((key.cos(), key.sin()), (-28.453949_f64).to_radians());
		assert!(
			(across + 0.2848).abs() < 1e-3 && (ahead - 0.9586).abs() < 1e-3,
			"{across} {ahead}"
		);
		let key = (-45.0_f64).to_radians();
		let (across, ahead) = strafe_deltas((key.cos(), key.sin()), (-135.0_f64).to_radians());
		assert!((across - 1.0).abs() < 1e-6 && ahead.abs() < 1e-6);
	}

	/// Player-aiming AIM-S6, the table of the grid: 0.994 toward and away, 0.938 at 45 and 135 degrees, 0.746 across, every one within 1 percent.
	#[test]
	fn the_speeds_at_the_clip_positions_are_the_measured_ones() {
		for (degrees, wanted) in
			[(0.0, 0.994), (45.0, 0.938), (90.0, 0.746), (135.0, 0.938), (180.0, 0.994)]
		{
			assert!(
				within_percent(speed_at(degrees), wanted, 1.0),
				"{degrees}: {}",
				speed_at(degrees)
			);
		}
	}

	/// Client-rates G5, the two facings of the older run: 0.9944 toward and away and 0.7458 across at the screen-up facing, 0.9153 toward
	/// and away at the screen-right facing (16.55 degrees off the key, where the grid's rows are 5 to 6 degrees apart and the speed falls
	/// 7 percent between two of them), 0.7457 and 0.7351 across it; the table's straight lines between its rows are within 5 percent.
	#[test]
	fn the_older_measured_speeds_are_reproduced() {
		let up = -135.0;
		assert!(within_percent(speed_for_key(-135.0, up), 0.9944, 1.0), "toward, up");
		assert!(within_percent(speed_for_key(45.0, up), 0.9944, 1.0), "away, up");
		assert!(within_percent(speed_for_key(135.0, up), 0.7458, 1.0), "across, left");
		assert!(within_percent(speed_for_key(-45.0, up), 0.7458, 1.0), "across, right");
		let right = -28.453949;
		assert!(within_percent(speed_for_key(-45.0, right), 0.9153, 5.0), "toward, right");
		assert!(within_percent(speed_for_key(135.0, right), 0.9153, 5.0), "away, right");
		assert!(within_percent(speed_for_key(45.0, right), 0.7458, 5.0), "across, 73 degrees");
		assert!(within_percent(speed_for_key(-135.0, right), 0.7351, 5.0), "across, 106 degrees");
	}

	/// AIM-S6: the speed is the same either side of the facing, and it is not a line between the straight speed and the across speed: it
	/// is 0.822 at 58 degrees, dips to 0.706 at 83 to 97 degrees and is back to 0.746 at 90.
	#[test]
	fn the_speed_is_symmetric_and_dips_around_across() {
		for degrees in [13.0, 38.0, 58.0, 77.0, 103.0] {
			let mirrored = 180.0 - degrees;
			assert!(
				(speed_at(degrees) - speed_at(mirrored)).abs() < 0.03,
				"{degrees}: {} against {}",
				speed_at(degrees),
				speed_at(mirrored)
			);
		}
		assert!(within_percent(speed_at(58.0), 0.822, 1.0));
		assert!(within_percent(speed_at(83.0), 0.706, 1.0));
		assert!(speed_at(83.0) < speed_at(90.0), "the dip beside across");
		assert!(speed_at(45.0) > speed_at(0.0) - 0.08, "no straight line down to across");
	}

	/// The table is a file of rows: a row added in between is used, rows given out of order are sorted, a speed beyond the last row is the last.
	#[test]
	fn the_table_is_data() {
		let rows = parse_speed_rows("angle\tspeed\tsource\n180\t1.0\tx\n0\t2.0\tx\n90\t0.5\tx\n");
		assert_eq!(rows, vec![(0.0, 2.0), (90.0, 0.5), (180.0, 1.0)]);
		assert!((speed_in(&rows, 45.0) - 1.25).abs() < 1e-12);
		assert_eq!(speed_in(&rows, 200.0), 1.0);
		assert_eq!(speed_in(&rows, -3.0), 2.0);
		assert!(speed_rows().len() >= 40, "the repository's table is read");
	}

	/// The speed scales with the variable: the Nimble variable 1.2 against 0.72 is 1.667 times as fast.
	#[test]
	fn the_variable_scales_the_speed() {
		let slow = strafe_ground_speed(0.0, 1.0, 0.72);
		let quick = strafe_ground_speed(0.0, 1.0, 1.2);
		assert!((quick / slow - 1.2 / 0.72).abs() < 1e-6);
	}
}
