//! The aiming player's start, steady speed, direction of travel and stop, update by update, against the stock's logs of the same key scripts
//! (player-aiming AIM-S6, AIM-S8, AIM-M1): the motion oracle's `aim-a` and `aim-b` captures, bare hands, the right button held, a key down from
//! update 0 to update 120 and then up, the pointer 400 pixels away. Our player is set at the facing the stock settled at and aims at a far point
//! along it, then holds the same keys.
//!
//! The stock's places are 32-bit floats, 1/1024 tile apart at these coordinates, so each update's step is rounded to whole 1/1024 tiles on each
//! axis (a step of 12.3 units is 12). That is why the stock's measured speeds (0.994 toward the facing, 0.746 across) are 2.5 percent under and
//! 3.5 percent over the clips' sums (1.020 and 0.721), and why a step 20 degrees off an axis shows up to 2 degrees off its true direction (a
//! stock step of (12, 10) units is 39.8 degrees where the clips' (11.6, 10.4) are 42). `aim_stock_motion.rs` checks the clips against the same
//! places to the float. This test checks what the rounding leaves: the speed within 5 percent, the direction within the rounding and on the
//! stock's side of the key, and the start and stop curves as shares of each side's own steady speed, update by update. A row of the stock whose
//! frame was not about 1/60 s long is left out of the per-update comparison. The test skips when the captures are missing.

#[path = "support/model_pose.rs"]
mod model_pose;
mod support;

use std::path::{Path, PathBuf};

use model_pose::aiming_player;
use pz_core::local_config::repo_root;
use pz_player::PlayerKeys;
use pz_player::logic::keys::MoveKeys;
use serde_json::Value;
use support::player_game::Game;

const SETS: [&str; 2] = ["aim-a", "aim-b"];
const SECONDS_PER_UPDATE: f64 = 1.0 / 60.0;
/// The update of the key release in every log.
const RELEASE_UPDATE: usize = 120;
/// The updates compared at the start and at the stop, and how far ours may be from the stock's in time.
const CURVE_UPDATES: usize = 14;
const SHIFTS: isize = 1;
/// The steady part of the hold: one cycle of the strafe clips is 56 updates at the strafe variable 0.72, and the travel within a cycle is not
/// even, so a whole cycle is compared (the stock's and ours start their cycles a few updates apart).
const STEADY_FROM: usize = 40;
const STEADY_TO: usize = STEADY_FROM + 56;
/// A frame of the stock that is about 1/60 s long, in milliseconds.
const FRAME_MS: std::ops::RangeInclusive<i64> = 15..=18;
/// Share of the steady speed: one place step on a diagonal is 0.085 to 0.105 of it (0.083 tile a second over the steady 0.79 to 0.99), and the
/// clips' ease (an S) leaves the stock's line of whole-unit steps by up to 0.05 more (measured: the largest difference is 0.132).
const SHARE_WITHIN: f64 = 0.14;
/// The steady speed against the stock's: the rounding of the stock's places is 3.5 percent at most on the axes.
const STEADY_WITHIN_PERCENT: f64 = 5.0;
/// The direction of travel against the stock's, in degrees: the rounding of the stock's steps.
const DIRECTION_WITHIN_DEGREES: f64 = 2.5;
/// A stock direction this far from the key's shows that the test sees the clips' sum and not the key (AIM-S6: up to 5 degrees).
const OFF_THE_KEY_DEGREES: f64 = 2.0;

/// One recorded update.
struct Row {
	keys: String,
	place: [f64; 2],
	facing: f64,
	ms: i64,
}

fn scenarios() -> Vec<PathBuf> {
	let mut files = Vec::new();
	for set in SETS {
		let dir = repo_root().join(".local/golden/player_motion").join(set);
		let Ok(entries) = std::fs::read_dir(&dir) else {
			continue;
		};
		files.extend(entries.filter_map(|entry| entry.ok()).map(|entry| entry.path()).filter(
			|path| {
				let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
				name.starts_with("aim_") && name.ends_with(".jsonl") && !name.contains('@')
			},
		));
	}
	files.sort();
	files
}

fn rows(path: &Path) -> Vec<Row> {
	let text = std::fs::read_to_string(path).expect("the log reads");
	text.lines()
		.filter_map(|line| serde_json::from_str::<Value>(line).ok())
		.filter(|row| row["kind"] == "update")
		.map(|row| Row {
			keys: row["keys"].as_str().unwrap_or("").to_owned(),
			place: [row["pos"][0].as_f64().unwrap(), row["pos"][1].as_f64().unwrap()],
			facing: row["facing"].as_f64().unwrap(),
			ms: row["ms"].as_i64().unwrap(),
		})
		.collect()
}

fn move_keys(letters: &str) -> MoveKeys {
	MoveKeys {
		forward: letters.contains('W'),
		backward: letters.contains('S'),
		left: letters.contains('A'),
		right: letters.contains('D'),
	}
}

fn hold(
	game: &mut Game,
	keys: MoveKeys,
	run: bool,
) {
	let mut pressed = game.runner.resources.write::<PlayerKeys>().expect("the keys");
	pressed.moves = keys;
	pressed.run = run;
}

fn speed(
	from: [f64; 2],
	to: [f64; 2],
) -> f64 {
	(to[0] - from[0]).hypot(to[1] - from[1]) / SECONDS_PER_UPDATE
}

/// The place of the player before the script and after each of its updates: the keys down for 120 updates, then up for 20.
fn our_places(
	facing: f64,
	letters: &str,
	run: bool,
) -> Option<Vec<[f64; 2]>> {
	let mut game = aiming_player(facing, "")?;
	let first = game.place();
	let mut places = vec![[first.0, first.1]];
	hold(&mut game, move_keys(letters), run);
	for update in 0..RELEASE_UPDATE + 20 {
		if update == RELEASE_UPDATE {
			hold(&mut game, MoveKeys::default(), run);
		}
		game.tick();
		let at = game.place();
		places.push([at.0, at.1]);
	}
	Some(places)
}

/// The steady speed and direction of travel (degrees) over the steady part.
fn steady_of(places: impl Fn(usize) -> [f64; 2]) -> (f64, f64) {
	let (from, to) = (places(STEADY_FROM), places(STEADY_TO));
	let updates = (STEADY_TO - STEADY_FROM) as f64;
	(
		(to[0] - from[0]).hypot(to[1] - from[1]) / updates / SECONDS_PER_UPDATE,
		(to[1] - from[1]).atan2(to[0] - from[0]).to_degrees(),
	)
}

fn shortest(
	from: f64,
	to: f64,
) -> f64 {
	(to - from + 540.0).rem_euclid(360.0) - 180.0
}

/// The world direction of the keys (degrees, east 0, south 90).
fn key_direction_degrees(letters: &str) -> f64 {
	let (east, south) = move_keys(letters).world_direction().expect("the keys give a direction");
	south.atan2(east).to_degrees()
}

/// The share of the steady speed after each update: the stock's, `None` where its frame was not about 1/60 s long, and ours.
fn shares(
	stock: &[Row],
	ours: &[[f64; 2]],
	steady: (f64, f64),
) -> Vec<(Option<f64>, f64)> {
	(1..stock.len())
		.map(|update| {
			let usual = FRAME_MS.contains(&(stock[update].ms - stock[update - 1].ms));
			(
				usual.then(|| speed(stock[update - 1].place, stock[update].place) / steady.0),
				speed(ours[update], ours[update + 1]) / steady.1,
			)
		})
		.collect()
}

/// Compares the shares of the two sides update by update over `CURVE_UPDATES` updates from `first`. The key's route to the stock takes two to
/// four updates and its time is not the same in every run (the spec's "about 4 updates"), so ours is allowed to be up to `SHIFTS` updates early
/// or late as a whole; the best fit must stay within `SHARE_WITHIN` on every row of the stock whose frame was usual. Returns the shift used.
fn compare_curve(
	name: &str,
	what: &str,
	shares: &[(Option<f64>, f64)],
	first: usize,
) -> isize {
	let worst_at = |shift: isize| {
		(first..first + CURVE_UPDATES)
			.filter_map(|update| {
				let stock = shares[update].0?;
				Some((stock - shares[(update as isize + shift) as usize].1).abs())
			})
			.fold(0.0, f64::max)
	};
	let (shift, worst) = (-SHIFTS..=SHIFTS)
		.map(|shift| (shift, worst_at(shift)))
		.min_by(|a, b| a.1.total_cmp(&b.1))
		.expect("some shifts");
	assert!(
		worst <= SHARE_WITHIN,
		"{name} {what}: at best (ours {shift} updates late) the shares differ by {worst:.3}"
	);
	shift
}

#[test]
fn the_aiming_walk_starts_travels_and_stops_as_the_stock_does() {
	let files = scenarios();
	if files.is_empty() {
		eprintln!("skipped: no aim captures");
		return;
	}
	let (mut compared, mut off_the_key) = (0, 0);
	let (mut worst_speed, mut worst_direction) = (0.0f64, 0.0f64);
	let mut worst_shift = 0;
	for path in files {
		let name = path.file_stem().and_then(|n| n.to_str()).unwrap_or("").to_owned();
		let stock = rows(&path);
		if stock.len() < RELEASE_UPDATE + 20 {
			continue;
		}
		let letters = stock[0].keys.clone();
		let Some(ours) = our_places(stock[STEADY_FROM].facing, &letters, name.ends_with("_run"))
		else {
			return;
		};
		let stock_steady = steady_of(|update| stock[update].place);
		let our_steady = steady_of(|update| ours[update + 1]);
		let percent = (our_steady.0 / stock_steady.0 - 1.0).abs() * 100.0;
		let turned = shortest(stock_steady.1, our_steady.1).abs();
		worst_speed = worst_speed.max(percent);
		worst_direction = worst_direction.max(turned);
		assert!(
			percent <= STEADY_WITHIN_PERCENT,
			"{name}: steady {} against {}",
			our_steady.0,
			stock_steady.0
		);
		assert!(
			turned <= DIRECTION_WITHIN_DEGREES,
			"{name}: the step goes {} degrees, the stock's {}",
			our_steady.1,
			stock_steady.1
		);
		let key = key_direction_degrees(&letters);
		let stock_off = shortest(key, stock_steady.1);
		if stock_off.abs() > OFF_THE_KEY_DEGREES {
			off_the_key += 1;
			let our_off = shortest(key, our_steady.1);
			assert!(
				our_off * stock_off > 0.0 && (our_off - stock_off).abs() < stock_off.abs(),
				"{name}: the stock goes {stock_off:.2} degrees off its key, ours {our_off:.2}: not the clips' sum"
			);
		}
		let shares = shares(&stock, &ours, (stock_steady.0, our_steady.0));
		let late = compare_curve(&name, "start", &shares, SHIFTS as usize)
			.abs()
			.max(compare_curve(&name, "stop", &shares, RELEASE_UPDATE).abs());
		worst_shift = worst_shift.max(late);
		compared += 1;
	}
	eprintln!(
		"{compared} scenarios; the steady speed is within {worst_speed:.1} percent and the direction within {worst_direction:.2} degrees of the stock's; the curves fit within {worst_shift} updates; {off_the_key} travel more than {OFF_THE_KEY_DEGREES} degrees off their keys"
	);
	assert!(compared == 0 || off_the_key > 0, "no scenario tells the clips' sum from the key");
}
