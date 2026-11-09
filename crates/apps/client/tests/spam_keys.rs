//! Spamming opposite direction keys at run next to a wall and a fence: the player never crosses the wall, never takes a step larger than
//! its run allows, and keeps moving when a key is held (the owner's reports of the character "going outside where it should be", flying
//! outward and freezing). The game is the single-player one of the local install, driven by held keys without a window; the tests say so
//! and pass without the install.

use std::time::Duration;

use clap::Parser;
use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::play::{self, CameraFacts, Play, PlayInput};
use pz_core::local_config::oracle_install;
use pz_render_shared::projection::FollowedPosition;

const TICK: Duration = Duration::from_nanos(16_666_667);
/// The west face of the house wall the collision probes walk at (client-rates O4).
const WALL_EDGE_X: f64 = 10725.0;
/// The most one update may move a running player: the overshoot of the run start is 5.0 tiles a second, 0.083 a tile an update; a margin
/// for the sprint's turn.
const MOST_PER_UPDATE: f64 = 0.12;

/// The command line of the game under test; `PZR_TEST_ARGS` adds flags (for example `--profile faithful` or `--no-animation`).
fn test_arguments() -> Vec<String> {
	let mut arguments = vec!["pz-client".to_owned(), "--single-player".to_owned()];
	arguments.extend(
		std::env::var("PZR_TEST_ARGS").unwrap_or_default().split_whitespace().map(str::to_owned),
	);
	arguments
}

fn game_at(at: (f64, f64)) -> Option<Box<dyn Play>> {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return None;
	}
	let run = Args::try_parse_from(test_arguments())
		.expect("the arguments parse")
		.into_run()
		.expect("a run");
	let start = FollowedPosition {
		x: at.0,
		y: at.1,
		level: 0.0,
	};
	Some(play::start(&run, start).expect("the game starts").expect("a single-player game"))
}

fn keys(direction: &str) -> HeldDirections {
	let (up, down, left, right) = match direction {
		"NE" => (false, false, false, true),
		"E" => (false, true, false, true),
		"SW" => (false, false, true, false),
		"W" => (true, false, true, false),
		_ => (false, false, false, false),
	};
	HeldDirections {
		up,
		down,
		left,
		right,
	}
}

fn place(game: &dyn Play) -> (f64, f64) {
	let summary = game.summary();
	let at = summary["player"].as_array().expect("the player stands somewhere");
	(at[0].as_f64().expect("x"), at[1].as_f64().expect("y"))
}

fn update(
	game: &mut dyn Play,
	held: HeldDirections,
	run: bool,
) {
	let gait = HeldGaitKeys {
		run,
		..HeldGaitKeys::default()
	};
	game.step(PlayInput {
		held,
		gait,
		elapsed: TICK,
		camera: CameraFacts::default(),
	});
}

/// A small repeatable generator of key intervals of 2 to 8 updates.
fn intervals(mut seed: u32) -> impl FnMut() -> usize {
	move || {
		seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
		2 + (seed >> 24) as usize % 7
	}
}

/// Spams `first` and `second` in turn at run, with a clean switch, a gap of one update or an overlap of one update between them, from
/// `start`. Returns the largest step, the updates with a key held and no movement, the updates, and the farthest east.
fn spam(
	start: (f64, f64),
	first: &str,
	second: &str,
	variant: &str,
	seed: u32,
) -> Option<(f64, usize, usize, f64)> {
	let mut game = game_at(start)?;
	for _ in 0..30 {
		update(game.as_mut(), keys(""), false);
	}
	let mut next = intervals(seed);
	let (mut worst, mut still, mut total, mut east) = (0.0f64, 0, 0, start.0);
	let mut last;
	for press in 0..120 {
		let direction = if press % 2 == 0 {
			first
		} else {
			second
		};
		match variant {
			"gap" => update(game.as_mut(), keys(""), true),
			"overlap" => update(
				game.as_mut(),
				HeldDirections {
					up: false,
					down: false,
					left: true,
					right: true,
				},
				true,
			),
			_ => {}
		}
		// The extra update moves the player too: the steps below are single updates.
		last = place(game.as_ref());
		for _ in 0..next() {
			update(game.as_mut(), keys(direction), true);
			let now = place(game.as_ref());
			let step = (now.0 - last.0).hypot(now.1 - last.1);
			assert!(step.is_finite(), "{variant}: the place is not a number");
			worst = worst.max(step);
			still += usize::from(step * 60.0 < 0.3);
			total += 1;
			east = east.max(now.0);
			last = now;
		}
	}
	Some((worst, still, total, east))
}

#[test]
fn spamming_toward_the_house_wall_never_crosses_it_or_jumps() {
	for variant in ["clean", "gap", "overlap"] {
		for seed in [1, 2, 3] {
			// Close to the wall (its west face is x = 10725) so that every run at E reaches it.
			let Some((worst, still, total, east)) =
				spam((10724.0, 10271.5), "E", "W", variant, seed)
			else {
				return;
			};
			eprintln!(
				"{variant} {seed}: largest step {worst:.3} tile, {still} of {total} updates nearly still, farthest east {east:.3}"
			);
			assert!(
				east < WALL_EDGE_X,
				"{variant} {seed}: the player was at x = {east}, past the wall"
			);
			assert!(worst < MOST_PER_UPDATE, "{variant} {seed}: a step of {worst} tile");
		}
	}
}

#[test]
fn spamming_a_and_d_at_the_scene_start_never_jumps() {
	// The start of `--single-player`: a chain-link fence and a gate lie north-east.
	for variant in ["clean", "gap", "overlap"] {
		for seed in [4, 5] {
			let Some((worst, still, total, _)) = spam((10690.5, 9377.5), "NE", "SW", variant, seed)
			else {
				return;
			};
			eprintln!(
				"{variant} {seed}: largest step {worst:.3} tile, {still} of {total} updates nearly still"
			);
			assert!(worst < MOST_PER_UPDATE, "{variant} {seed}: a step of {worst} tile");
		}
	}
}

/// The updates a played game runs follow the real time, whatever the rate of the frames that drive it (the owner's display runs at 165 a
/// second): 300 updates in 5 seconds at 60, 89, 144 and 165 passes a second, and with keys held no 100 ms goes by without the player or the
/// pose changing.
#[test]
fn the_updates_follow_the_clock_at_any_frame_rate_and_the_player_never_stands_frozen_while_a_key_is_held()
 {
	for rate in [60.0f64, 89.0, 144.0, 165.0, 240.0] {
		let Some(mut game) = game_at((10628.5, 9278.5)) else {
			return;
		};
		let pass = Duration::from_secs_f64(1.0 / rate);
		let passes = (5.0 * rate) as usize;
		let held = keys("E");
		let mut last_ticks = 0u64;
		let mut last_change_pass = 0usize;
		let mut longest_unchanged = 0usize;
		let mut last = place(game.as_ref());
		for index in 1..=passes {
			game.step(PlayInput {
				held,
				gait: HeldGaitKeys {
					run: true,
					..HeldGaitKeys::default()
				},
				elapsed: pass,
				camera: CameraFacts::default(),
			});
			let now = place(game.as_ref());
			if now != last {
				last = now;
				last_change_pass = index;
			}
			longest_unchanged = longest_unchanged.max(index - last_change_pass);
			last_ticks = game.summary()["ticks"].as_u64().expect("the ticks");
		}
		let unchanged_ms = longest_unchanged as f64 / rate * 1000.0;
		eprintln!(
			"{rate} passes a second: {last_ticks} updates in 5 s; the longest time the player's place stayed put {unchanged_ms:.0} ms"
		);
		assert!(last_ticks.abs_diff(300) <= 2, "{rate}: {last_ticks} updates");
		// Passes between two updates change nothing by themselves: the longest gap is one update (17 ms) plus a pass.
		assert!(
			unchanged_ms < 100.0 + 1000.0 / rate,
			"{rate}: the player stood still for {unchanged_ms} ms with a key held"
		);
	}
}
