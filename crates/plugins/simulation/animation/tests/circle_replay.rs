//! A run, then the four direction keys in turn every 20 updates (`circle4_run_asdw_20` of the player-motion harness: its key schedule is
//! read from the stock's own log in `.local/golden/player_motion/circle-b`) played through the animated player. Two invariants that need no
//! golden numbers (animation-state AS27, AS29): a turn-around node whose flag fell is never the same node again (a new turn-around plays its
//! clip from the first frame), and a turn clip never holds its last frame at weight above a half while the flag is up and a key is held.
//! Skipped when the golden is missing.

mod support;

use pz_animation::Animator;
use pz_core::local_config::repo_root;
use pz_player::PlayerSpeedSource;
use pz_player::logic::keys::MoveKeys;
use serde_json::Value;
use support::player_game::{Game, game_facing};

const SCENARIO_LOG: &str = ".local/golden/player_motion/circle-b/circle4_run_asdw_20.jsonl";

/// The updates the player stands before the key script starts (the harness's settle).
const SETTLE_UPDATES: usize = 120;

/// The player faces south-east when the script starts.
const START_FACING_RADIANS: f64 = std::f64::consts::FRAC_PI_4;

/// The seconds of one update at 60 a second, and the clip speed of the turn-around nodes (1.04): a node that has played `n` updates is at
/// most `n` steps into its clip.
const CLIP_STEP_SECONDS: f32 = 1.04 / 60.0;

/// The weight above which a turn clip on its last frame is a held pose (animation-state AS29).
const HELD_LAST_FRAME_WEIGHT: f32 = 0.5;

/// A speed under this many tiles a second with a direction key held is a crawl (a quarter of the run's steady 4.2), and the longest stretch
/// the stock's clean run has is 1 update; the gate of the task allows one more.
const CRAWL_UNDER_TILES_PER_SECOND: f64 = 1.06;
const LONGEST_CRAWL_UPDATES: usize = 2;

/// The updates of running in the first direction before the circle: the start from rest is not part of the crawl count.
const LEAD_IN_UPDATES: usize = 120;

/// The key sets of every update of the script, as the log writes them (`RA`: run and A).
fn scripted_keys() -> Option<Vec<String>> {
	let text = std::fs::read_to_string(repo_root().join(SCENARIO_LOG)).ok()?;
	Some(
		text.lines()
			.filter_map(|line| serde_json::from_str::<Value>(line).ok())
			.filter(|row| row["kind"] == "update")
			.map(|row| row["keys"].as_str().unwrap_or_default().to_owned())
			.collect(),
	)
}

fn moves_of(keys: &str) -> MoveKeys {
	MoveKeys {
		forward: keys.contains('W'),
		backward: keys.contains('S'),
		left: keys.contains('A'),
		right: keys.contains('D'),
	}
}

/// What one update left of the turn-around nodes of the player.
struct TurnNodes {
	flag: bool,
	/// `(leaving, weight, clip time, clip finished)` of every turn node of the animator.
	nodes: Vec<(bool, f32, f32, bool)>,
}

fn turn_nodes(game: &Game) -> TurnNodes {
	let animator = game.runner.world.get::<&Animator>(game.player).expect("an animator");
	let nodes = animator
		.layers
		.iter()
		.flat_map(|layer| &layer.nodes)
		.filter(|live| live.name.starts_with("turn_run_180"))
		.map(|live| {
			let track = &live.tracks[0];
			(live.leaving, live.weight(), track.time, track.finished)
		})
		.collect();
	TurnNodes {
		flag: game.flag("isTurningAround"),
		nodes,
	}
}

#[test]
fn a_returned_turn_around_flag_starts_a_new_clip_and_no_clip_is_held_on_its_last_frame() {
	let Some(keys) = scripted_keys() else {
		eprintln!("skipped: no stock log at {SCENARIO_LOG}");
		return;
	};
	let Some(mut game) = game_facing(PlayerSpeedSource::ClipTravel, START_FACING_RADIANS) else {
		return;
	};
	for _ in 0..SETTLE_UPDATES {
		game.tick();
	}
	let (mut updates_since_rise, mut crawl, mut longest_crawl) = (0usize, 0usize, 0usize);
	let mut last_place = game.place();
	let mut rises = 0;
	for (update, held) in keys.iter().enumerate() {
		game.set_keys(moves_of(held), held.contains('R'), held.contains('P'));
		game.tick();
		let now = turn_nodes(&game);
		let was_up = updates_since_rise > 0;
		updates_since_rise = if now.flag {
			updates_since_rise + 1
		} else {
			0
		};
		rises += usize::from(now.flag && !was_up);
		for (leaving, weight, time, finished) in &now.nodes {
			// A node that is wanted has played only since the flag came up: its clip is that many steps in (one more for the update
			// a node is made a step after the flag).
			if !leaving {
				let steps = (updates_since_rise + 1) as f32;
				assert!(
					*time <= steps * CLIP_STEP_SECONDS + 1e-4,
					"update {update}: a turn node wanted for {updates_since_rise} updates is {time} s into its clip"
				);
			}
			let key_held = held.contains(['W', 'A', 'S', 'D']);
			assert!(
				!(now.flag
					&& key_held
					&& *finished
					&& !leaving
					&& *weight > HELD_LAST_FRAME_WEIGHT),
				"update {update}: a turn clip holds its last frame at weight {weight} under a true flag"
			);
		}
		let place = game.place();
		let speed = (place.0 - last_place.0).hypot(place.1 - last_place.1) * 60.0;
		last_place = place;
		let circling = update >= LEAD_IN_UPDATES && held.contains(['W', 'A', 'S', 'D']);
		crawl = if circling && speed < CRAWL_UNDER_TILES_PER_SECOND {
			crawl + 1
		} else {
			0
		};
		longest_crawl = longest_crawl.max(crawl);
	}
	assert!(rises >= 8, "the circle has turn-arounds: {rises}");
	assert!(longest_crawl <= LONGEST_CRAWL_UPDATES, "a crawl of {longest_crawl} updates");
}
