//! The player on open ground never stops while keys are held: runs and sprints of 20 seconds from the scene's start in each direction, with
//! the direction keys alternated, read per update through the client's `Play`. Zero-motion stretches with keys held, and steps larger than
//! the speed allows, are listed. Needs the local install; says so and passes without.

use std::time::Duration;

use clap::Parser;
use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::play::{self, CameraFacts, Play, PlayInput};
use pz_core::local_config::oracle_install;
use pz_render_shared::projection::FollowedPosition;

/// A stall is this many updates in a row with keys held and no step. The start-up from standing with a turn of 180 degrees takes up to
/// 14 updates in which the clips move nothing (client-rates G4), and a clip that waits longer than 0.75 s (45 updates) is given up for the
/// fitted lines (D101), so anything over 50 is a player that stands still on open ground.
const STALL_UPDATES: usize = 50;

const TICK: Duration = Duration::from_nanos(16_666_667);

fn keys(direction: &str) -> HeldDirections {
	let (up, down, left, right) = match direction {
		"N" => (true, false, false, true),
		"NE" => (false, false, false, true),
		"E" => (false, true, false, true),
		"" => (false, false, false, false),
		"SE" => (false, true, false, false),
		"S" => (false, true, true, false),
		"SW" => (false, false, true, false),
		"W" => (true, false, true, false),
		_ => (true, false, false, false),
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
	let at = summary["player"].as_array().expect("a player");
	(at[0].as_f64().expect("x"), at[1].as_f64().expect("y"))
}

struct Run {
	stalls: Vec<(usize, usize, (f64, f64))>,
	largest_step: f64,
}

fn run_20_seconds(
	start: (f64, f64),
	sequence: &[(&str, usize)],
	gait: HeldGaitKeys,
) -> Option<Run> {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return None;
	}
	let mut arguments = vec!["pz-client", "--single-player"];
	if std::env::var("PZR_NO_ANIMATION").is_ok_and(|value| !value.is_empty()) {
		arguments.push("--no-animation");
	}
	let run = Args::try_parse_from(arguments).ok()?.into_run().ok()?;
	let mut game = play::start(
		&run,
		FollowedPosition {
			x: start.0,
			y: start.1,
			level: 0.0,
		},
	)
	.ok()??;
	for _ in 0..30 {
		game.step(PlayInput {
			elapsed: TICK,
			..PlayInput::default()
		});
	}
	let mut result = Run {
		stalls: Vec::new(),
		largest_step: 0.0,
	};
	let mut before = place(game.as_ref());
	let (mut tick, mut still_since) = (0usize, None::<usize>);
	'outer: for _ in 0..4 {
		for (direction, updates) in sequence {
			for _ in 0..*updates {
				game.step(PlayInput {
					held: keys(direction),
					gait,
					elapsed: TICK,
					camera: CameraFacts::default(),
				});
				let now = place(game.as_ref());
				let step = (now.0 - before.0).hypot(now.1 - before.1);
				result.largest_step = result.largest_step.max(step);
				if step < 1e-9 && tick > 40 && !direction.is_empty() {
					still_since.get_or_insert(tick);
				} else if let Some(from) = still_since.take()
					&& tick - from >= STALL_UPDATES
				{
					result.stalls.push((from, tick - from, before));
				}
				before = now;
				tick += 1;
				if tick >= 1200 {
					break 'outer;
				}
			}
		}
	}
	Some(result)
}

#[test]
fn running_and_sprinting_on_open_ground_never_stalls() {
	let sequences: [(&str, &[(&str, usize)]); 8] = [
		("A/D every 10 updates", &[("SW", 10), ("NE", 10)]),
		("A/D every 3 updates", &[("SW", 3), ("NE", 3)]),
		("W, then D, long", &[("NW", 90), ("NE", 90)]),
		("A, gap, D, gap (the keys of a hand)", &[("SW", 9), ("", 2), ("NE", 9), ("", 2)]),
		("A, short gap, D, short gap", &[("SW", 9), ("", 1), ("NE", 9), ("", 1)]),
		(
			"A, D with gaps of 0 to 3",
			&[
				("SW", 9),
				("", 3),
				("NE", 8),
				("", 2),
				("SW", 10),
				("", 0),
				("NE", 9),
				("", 1),
				("SW", 7),
				("", 2),
			],
		),
		("A, D every 8 with a gap of 1", &[("SW", 8), ("", 1), ("NE", 8), ("", 1)]),
		("A, D every 12 with a gap of 2", &[("SW", 12), ("", 2), ("NE", 12), ("", 2)]),
	];
	let mut stalled = Vec::new();
	for (name, sequence) in sequences {
		for (gait_name, gait) in [
			(
				"run",
				HeldGaitKeys {
					run: true,
					..HeldGaitKeys::default()
				},
			),
			(
				"sprint",
				HeldGaitKeys {
					sprint: true,
					..HeldGaitKeys::default()
				},
			),
		] {
			let Some(result) = run_20_seconds((10690.5, 9390.5), sequence, gait) else {
				return;
			};
			println!(
				"{name} {gait_name}: stalls {:?}, largest step {:.4}",
				result.stalls, result.largest_step
			);
			if !result.stalls.is_empty() {
				stalled.push((name, gait_name));
			}
		}
	}
	assert!(stalled.is_empty(), "stalled on open ground: {stalled:?}");
}

/// A reversal on open ground: after 2 seconds of running in one direction the opposite key is held. How many updates the player makes no
/// step (the 180-degree turn), by gait, with the clips (the default) and, with `PZR_NO_ANIMATION` set, with the fitted lines.
#[test]
fn a_reversal_costs_how_many_updates() {
	if oracle_install().is_err() {
		return;
	}
	for (gait_name, gait) in [
		("walk", HeldGaitKeys::default()),
		(
			"run",
			HeldGaitKeys {
				run: true,
				..HeldGaitKeys::default()
			},
		),
		(
			"sprint",
			HeldGaitKeys {
				sprint: true,
				..HeldGaitKeys::default()
			},
		),
	] {
		let mut arguments = vec!["pz-client", "--single-player"];
		if std::env::var("PZR_NO_ANIMATION").is_ok_and(|value| !value.is_empty()) {
			arguments.push("--no-animation");
		}
		let run = Args::try_parse_from(arguments).unwrap().into_run().unwrap();
		let mut game = play::start(
			&run,
			FollowedPosition {
				x: 10690.5,
				y: 9395.5,
				level: 0.0,
			},
		)
		.unwrap()
		.unwrap();
		let step = |direction: &str, game: &mut Box<dyn Play>| {
			let before = place(game.as_ref());
			game.step(PlayInput {
				held: keys(direction),
				gait,
				elapsed: TICK,
				camera: CameraFacts::default(),
			});
			let now = place(game.as_ref());
			(now.0 - before.0).hypot(now.1 - before.1)
		};
		for _ in 0..30 {
			game.step(PlayInput {
				elapsed: TICK,
				..PlayInput::default()
			});
		}
		for _ in 0..120 {
			step("SW", &mut game);
		}
		let mut still = 0;
		let mut slow = 0;
		for _ in 0..90 {
			let moved = step("NE", &mut game);
			if moved < 1e-9 {
				still += 1;
			} else if moved < 0.02 {
				slow += 1;
			}
		}
		println!(
			"{gait_name}: reversing SW to NE: {still} updates without a step, {slow} with a step under 0.02 (of 90)"
		);
	}
}
