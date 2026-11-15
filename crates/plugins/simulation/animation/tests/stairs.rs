//! A character on stairs moves at three quarters of the step and its height follows its place along the piece, with the level changing at
//! the top (player-traversal TV23; player-locomotion PL-M3, PL-M4), on the install's animation data.

mod support;

use support::traversal::{
	BOTTOM_ROW, COLUMN, TOP_ROW, game_over, height, level, place, stairwell, state,
};

/// One sample of a walk: the place, the height and the update's step.
struct Sample {
	y: f64,
	z: f64,
	step: f64,
}

/// Walks south (down the stairs) with the gait's keys from `(20.5, 7.5)` on the level above, for `ticks` updates.
fn walk_down(
	run: bool,
	sprint: bool,
	ticks: usize,
) -> Option<Vec<Sample>> {
	let mut game = game_over(stairwell())?;
	place(&mut game, (COLUMN as f64 + 0.5, 6.5, 1), std::f64::consts::FRAC_PI_2);
	game.keys("S", run, sprint);
	let mut samples = Vec::new();
	let mut before = game.place();
	for _ in 0..ticks {
		game.tick();
		let now = game.place();
		samples.push(Sample {
			y: now.1,
			z: height(&game),
			step: (now.0 - before.0).hypot(now.1 - before.1),
		});
		before = now;
	}
	Some(samples)
}

/// TV23 (measured): going down at a walk the steady step on the stairs is 0.0273 tile an update (0.75 of the flat walk's 0.0364), a sprint's
/// 0.0664 (0.75 of 0.0885).
#[test]
fn the_steady_step_on_the_stairs_is_three_quarters_of_the_flat_one() {
	for (run, sprint, flat, name) in
		[(false, false, 0.0364, "walk"), (false, true, 0.0885, "sprint")]
	{
		let Some(samples) = walk_down(run, sprint, 420) else {
			return;
		};
		let on_stairs: Vec<f64> = samples
			.iter()
			.filter(|sample| sample.z > 0.1 && sample.z < 0.9)
			.skip(8)
			.map(|sample| sample.step)
			.collect();
		let steady = on_stairs.iter().sum::<f64>() / on_stairs.len() as f64;
		assert!(
			(steady / (0.75 * flat) - 1.0).abs() < 0.03,
			"{name}: {steady:.4} against {:.4}",
			0.75 * flat
		);
	}
}

/// PL-M4: the height is the piece's lerp of the place along it, and the descent from the landing starts at the top piece's high end.
#[test]
fn the_height_follows_the_place_along_the_pieces_and_the_level_drops_onto_the_top_piece() {
	let Some(samples) = walk_down(false, false, 420) else {
		return;
	};
	let entered = samples.iter().position(|sample| sample.z < 0.999).expect("went down");
	assert!(
		samples[entered].y > f64::from(TOP_ROW) - 0.1
			&& samples[entered].y < f64::from(TOP_ROW) + 0.2,
		"{}",
		samples[entered].y
	);
	for sample in samples.iter().filter(|sample| sample.z > 0.011 && sample.z < 0.999) {
		let expected = expected_height(sample.y);
		assert!(
			(sample.z - expected).abs() < 0.01,
			"y {:.3}: z {:.4} against {expected:.4}",
			sample.y,
			sample.z
		);
	}
	let last = samples.last().expect("samples");
	assert!(
		last.z.abs() < 1e-9 && last.y > f64::from(BOTTOM_ROW) + 1.0,
		"ended at z {} y {}",
		last.z,
		last.y
	);
}

/// The height of the stair going north from the bottom row's south edge: the three pieces end to end.
fn expected_height(y: f64) -> f64 {
	let row = y.floor() as i32;
	let along = 1.0 - (y - y.floor());
	let (low, high) = match row {
		r if r == BOTTOM_ROW => (0.01, 0.4333),
		r if r == BOTTOM_ROW - 1 => (0.4333, 0.7666),
		_ => (0.7666, 1.0),
	};
	low + (high - low) * along
}

/// Walking up from the foot ends on the level above, standing on the landing at height 1.
#[test]
fn a_walk_up_the_stairs_ends_on_the_level_above() {
	let Some(mut game) = game_over(stairwell()) else {
		return;
	};
	place(
		&mut game,
		(COLUMN as f64 + 0.5, f64::from(BOTTOM_ROW) + 1.5, 0),
		-std::f64::consts::FRAC_PI_2,
	);
	game.keys("N", false, false);
	let mut top = 0.0f64;
	for _ in 0..400 {
		game.tick();
		top = top.max(height(&game));
	}
	assert_eq!(level(&game), 1);
	assert!((height(&game) - 1.0).abs() < 1e-9, "z {}", height(&game));
	assert!((top - 1.0).abs() < 1e-9);
	assert_ne!(state(&game), "falling");
}
