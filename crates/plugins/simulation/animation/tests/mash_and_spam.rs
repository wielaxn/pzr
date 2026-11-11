//! Keys mashed in the middle of a sharp turn (the owner's third report of 2026-11-10: the player froze) and A and D spammed at short
//! periods (the second: the turn-around does not play every time), against the stock's captures `mash-a` and `owner2-a` of `player_motion`.
//!
//! The mechanism of the freeze was the turn-around flag: ours stayed true while the body was more than 45 degrees off the target, whichever
//! side of the body the target moved to, so the turn clip (which brakes and carries the player nowhere) stayed at full weight and took the
//! whole movement budget from the walk or run node (`walk`, keys D, W, S one update each: 69 updates under half a tile a second). The
//! stock drops the flag the update the target goes round to the other side; the clip then fades out in six updates and the walk or run
//! node carries the player on (its longest stretch under half a tile a second: 4 to 8 updates).

mod support;

use pz_player::PlayerSpeedSource;
use support::player_game::{Game, game_facing};

const SOUTH_WEST: &str = "SW";
const NORTH_EAST: &str = "NE";
const NORTH_WEST: &str = "NW";
const SOUTH_EAST: &str = "SE";
/// The body faces south-west when the script starts: the first keys ask for no turn.
const FACING_SOUTH_WEST_DEGREES: f64 = 135.0;
/// A steady gait is reached by then.
const HOLD_UPDATES: usize = 70;
/// The mash: the sharp turn's first updates, then the three keys one after the other for this long.
const TURN_UPDATES: usize = 4;
const MASH_UPDATES: usize = 120;
const MASH_PERIODS: [usize; 5] = [1, 2, 3, 5, 10];
/// The most updates in a row under this speed (tiles a second) while a key is held: the stock's longest stretch in 18 runs of 9 scenarios
/// was 8 (walk, period 1; run, period 1), the second number allows the update the key changes in.
const STANDING: f64 = 0.5;
const LONGEST_STOP_IN_THE_STOCK: usize = 8;

#[derive(Clone, Copy, Debug)]
enum Gait {
	Walk,
	Run,
	Sprint,
}

impl Gait {
	const ALL: [Gait; 3] = [Gait::Walk, Gait::Run, Gait::Sprint];

	fn keys(self) -> (bool, bool) {
		(matches!(self, Gait::Run), matches!(self, Gait::Sprint))
	}

	/// The lowest mean speed over the mash that still looks like the stock's (its means: walk 1.86 to 2.30, run 2.94 to 3.96, sprint 5.13 to 5.28).
	fn least_mean(self) -> f64 {
		match self {
			Gait::Walk => 1.5,
			Gait::Run => 2.5,
			Gait::Sprint => 4.5,
		}
	}
}

struct Mash {
	speeds: Vec<f64>,
}

/// The speed of every update of the mash.
fn mash(
	gait: Gait,
	period: usize,
) -> Option<Mash> {
	let mut game: Game = support::player_game::game_facing(
		PlayerSpeedSource::ClipTravel,
		FACING_SOUTH_WEST_DEGREES.to_radians(),
	)?;
	for _ in 0..30 {
		game.tick();
	}
	let (run, sprint) = gait.keys();
	game.keys(SOUTH_WEST, run, sprint);
	for _ in 0..HOLD_UPDATES {
		game.tick();
	}
	let mut last = game.place();
	let mut speeds = Vec::new();
	let mut step = |game: &mut Game, keys: &str| {
		game.keys(keys, run, sprint);
		game.tick();
		let place = game.place();
		speeds.push((place.0 - last.0).hypot(place.1 - last.1) * 60.0);
		last = place;
	};
	for _ in 0..TURN_UPDATES {
		step(&mut game, NORTH_EAST);
	}
	let cycle = [NORTH_EAST, NORTH_WEST, SOUTH_EAST];
	for number in 0..MASH_UPDATES / period {
		for _ in 0..period {
			step(&mut game, cycle[number % cycle.len()]);
		}
	}
	let from = TURN_UPDATES;
	Some(Mash {
		speeds: speeds.split_off(from),
	})
}

fn longest_stop(speeds: &[f64]) -> usize {
	let (mut run, mut longest) = (0, 0);
	for speed in speeds {
		run = if *speed < STANDING {
			run + 1
		} else {
			0
		};
		longest = longest.max(run);
	}
	longest
}

#[test]
fn mashing_keys_in_a_sharp_turn_never_stops_the_player_longer_than_the_stock_does() {
	for gait in Gait::ALL {
		for period in MASH_PERIODS {
			let Some(mashed) = mash(gait, period) else {
				return;
			};
			let stop = longest_stop(&mashed.speeds);
			let mean = mashed.speeds.iter().sum::<f64>() / mashed.speeds.len() as f64;
			assert!(
				stop <= LONGEST_STOP_IN_THE_STOCK,
				"{gait:?} period {period}: {stop} updates in a row under {STANDING} tiles a second"
			);
			assert!(
				mean >= gait.least_mean(),
				"{gait:?} period {period}: the mean speed was {mean:.2} tiles a second"
			);
		}
	}
}

/// The sprint has no turn-around node (its animation set has none: `isRunning` is false), so the spam plays none; the run plays the
/// turn-around clip, and every flip of the keys after a full turn (periods 30 and 45) starts one (the stock's `spam_run_30`, `spam_run_45`).
#[test]
fn a_spam_of_a_and_d_plays_the_run_turn_around_at_every_slow_flip_and_the_sprint_never() {
	for (gait, period, flips) in
		[(Gait::Run, 45, 6), (Gait::Run, 30, 6), (Gait::Sprint, 20, 6), (Gait::Sprint, 45, 6)]
	{
		let Some(mut game): Option<Game> =
			game_facing(PlayerSpeedSource::ClipTravel, FACING_SOUTH_WEST_DEGREES.to_radians())
		else {
			return;
		};
		for _ in 0..30 {
			game.tick();
		}
		let (run, sprint) = gait.keys();
		let (mut starts, mut before) = (0, Vec::<String>::new());
		for flip in 0..flips + 2 {
			let keys = if flip % 2 == 0 {
				SOUTH_WEST
			} else {
				NORTH_EAST
			};
			game.keys(keys, run, sprint);
			for _ in 0..period {
				game.tick();
				// the turn-around nodes that are wanted now (a leaving node is marked `-`)
				let now: Vec<String> = game
					.nodes()
					.split(' ')
					.filter(|node| node.contains(":turn_run_180"))
					.map(str::to_owned)
					.map(|node| node.split('(').next().unwrap_or_default().to_owned())
					.collect();
				if flip >= 2 && now.iter().any(|node| !before.contains(node)) {
					starts += 1;
				}
				before = now;
			}
		}
		match gait {
			Gait::Sprint => {
				assert_eq!(starts, 0, "sprint, period {period}: a turn-around node played")
			}
			_ => assert!(
				starts >= flips - 1,
				"run, period {period}: the turn-around started {starts} times in {flips} flips"
			),
		}
	}
}
