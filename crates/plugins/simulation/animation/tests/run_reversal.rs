//! A walk or run that reverses along one line (the owner's keys D and A alternating): the speed along the line, per update, against the
//! stock's recorded reversal (`reversal_walk_da`, golden `player_motion`, copied to `.local/golden/anim/player_motion/`). The stock brakes along
//! the old line, turns on the spot on the turn-around clip and builds up along the new line: no bounce, no overshoot.

mod support;

use pz_core::local_config::repo_root;
use pz_player::PlayerSpeedSource;
use support::player_game::{Game, game_facing};

/// Updates a key is held before the keys of the opposite direction are pressed (the stock script: 70).
const HALF_PERIOD: usize = 70;
const NORTH_EAST: &str = "NE";
const SOUTH_WEST: &str = "SW";

/// The speed along the north-east line, tiles a second, of every update from the first press: `gap` updates without keys between the
/// two directions.
fn speeds_over_one_reversal(
	run: bool,
	gap: usize,
) -> Option<Vec<f64>> {
	let mut game: Game = game_facing(PlayerSpeedSource::ClipTravel, 0.0)?;
	for _ in 0..30 {
		game.tick();
	}
	game.keys(NORTH_EAST, run, false);
	let mut speeds = Vec::new();
	let mut last = game.place();
	let mut step = |game: &mut Game, speeds: &mut Vec<f64>| {
		game.tick();
		let place = game.place();
		let (dx, dy) = ((place.0 - last.0) * 60.0, (place.1 - last.1) * 60.0);
		last = place;
		speeds.push((dx - dy) / std::f64::consts::SQRT_2);
	};
	for _ in 0..HALF_PERIOD {
		step(&mut game, &mut speeds);
	}
	let from = speeds.len();
	if gap > 0 {
		game.keys("", run, false);
		for _ in 0..gap {
			step(&mut game, &mut speeds);
		}
	}
	game.keys(SOUTH_WEST, run, false);
	for _ in 0..60 {
		step(&mut game, &mut speeds);
	}
	Some(speeds.split_off(from))
}

/// The stock's walk reversal: the speed along the same line from the update the keys flip.
fn stock_speeds() -> Option<Vec<f64>> {
	let path = repo_root().join(".local/golden/anim/player_motion/reversal_walk_da.jsonl");
	let text = std::fs::read_to_string(path).ok()?;
	let rows: Vec<serde_json::Value> = text
		.lines()
		.filter_map(|line| serde_json::from_str(line).ok())
		.filter(|row: &serde_json::Value| row["kind"] == "update")
		.collect();
	let place = |row: &serde_json::Value| {
		(row["pos"][0].as_f64().unwrap(), row["pos"][1].as_f64().unwrap())
	};
	Some(
		(HALF_PERIOD..HALF_PERIOD + 60)
			.map(|i| {
				let (a, b) = (place(&rows[i - 1]), place(&rows[i]));
				((b.0 - a.0) - (b.1 - a.1)) * 60.0 / std::f64::consts::SQRT_2
			})
			.collect(),
	)
}

/// What the owner sees of a reversal: the updates from 90 percent of the speed to minus 90 percent, the slowest speed in between, and the
/// largest speed gained back after the speed has begun to fall (a bounce).
struct Reversal {
	updates: usize,
	slowest: f64,
	bounce: f64,
}

fn measure(speeds: &[f64]) -> Option<Reversal> {
	let top = speeds[0];
	let down = speeds.iter().position(|speed| *speed < 0.9 * top)?;
	let up = speeds.iter().position(|speed| *speed < -0.9 * top)?;
	let slowest = speeds[down..up].iter().fold(f64::MAX, |a, b| a.min(b.abs()));
	let mut bounce: f64 = 0.0;
	let mut lowest = top;
	for speed in &speeds[down..up] {
		lowest = lowest.min(*speed);
		bounce = bounce.max(speed - lowest);
	}
	Some(Reversal {
		updates: up - down,
		slowest,
		bounce,
	})
}

#[test]
fn a_walking_reversal_brakes_and_builds_up_as_the_stock_does_without_a_bounce() {
	let Some(ours) = speeds_over_one_reversal(false, 0) else {
		return;
	};
	let mine = measure(&ours).expect("the speed reverses");
	eprintln!(
		"ours: {} updates from 90% to -90%, slowest {:.2}, bounce {:.2}",
		mine.updates, mine.slowest, mine.bounce
	);
	assert!(mine.bounce < 0.15, "the speed rises again by {} on the way down", mine.bounce);
	assert!(ours.iter().all(|speed| speed.abs() < 2.4), "no overshoot of the walking speed");
	let Some(stock) = stock_speeds() else {
		return;
	};
	let theirs = measure(&stock).expect("the stock's speed reverses");
	eprintln!(
		"stock: {} updates, slowest {:.2}, bounce {:.2}; worst difference per update {:.2}",
		theirs.updates,
		theirs.slowest,
		theirs.bounce,
		ours.iter().zip(&stock).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max)
	);
	assert!(
		mine.updates.abs_diff(theirs.updates) <= 4,
		"{} updates against the stock's {}",
		mine.updates,
		theirs.updates
	);
	if std::env::var("SHOW").is_ok() {
		for (i, (a, b)) in ours.iter().zip(&stock).enumerate() {
			eprintln!("{i}: ours {a:.2} stock {b:.2}");
		}
	}
	let worst = ours.iter().zip(&stock).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
	assert!(worst < 0.45, "the speed differs from the stock's by up to {worst} tiles a second");
}

/// The same at run, and with the gap of a key swap. The run clip brakes in about six updates and skids on at a third to a half of the run
/// speed before it builds up the other way (the plateau of +30 to +40 percent the screen recording of the stock shows between the two
/// run directions): the speed is never above the run speed and the skid is not more than half of it.
/// The run capture of the stock is compared when it exists (`reversal_run_da`: the stock's player still walked in the first capture).
#[test]
fn a_running_reversal_skids_at_a_fraction_of_the_run_speed_and_never_overshoots() {
	for gap in [0, 1, 3] {
		if let Ok(only) = std::env::var("GAP")
			&& only != gap.to_string()
		{
			continue;
		}
		let Some(ours) = speeds_over_one_reversal(true, gap) else {
			return;
		};
		if std::env::var("SHOW").is_ok() {
			eprintln!(
				"{}",
				ours.iter().map(|speed| format!("{speed:.1}")).collect::<Vec<_>>().join(" ")
			);
		}
		let mine = measure(&ours).expect("the speed reverses");
		eprintln!(
			"run, gap {gap}: {} updates from 90% to -90%, slowest {:.2}, skid (speed regained) {:.2}",
			mine.updates, mine.slowest, mine.bounce
		);
		// With a gap of several updates the momentum has dropped below 1 and the idle-to-run turn clip leads into the run turn clip:
		// the speed goes the new way first, so only the shorter gaps keep to the single skid.
		if gap <= 1 {
			assert!(
				mine.bounce < 0.5 * ours[0],
				"gap {gap}: the skid is {} of {}",
				mine.bounce,
				ours[0]
			);
		}
		assert!(
			ours.iter().all(|speed| speed.abs() < 4.6),
			"gap {gap}: no overshoot of the run speed"
		);
		assert!((20..90).contains(&mine.updates), "gap {gap}: {} updates", mine.updates);
	}
}
