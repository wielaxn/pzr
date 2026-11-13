//! A sprint that ends while the body is still turning, through the scheduler (locomotion matrix LM2; QUESTIONS
//! `anim.state.nonode.reset.001`). The stock's rows, all 56 updates in which no node of any layer was live (the sprint stops of
//! `adspam_rest_sprint_*`, `circle_sprint_*`, `spam_sprint_*`): one update with no node and the body standing still, then one update with the
//! idle node, the three turn flags false and the body still, then the flags worked out again from the twist and the body moving with the
//! turn clip. The rows are in the stock's goldens (gitignored); this plays the same shape on open ground.

mod support;

use pz_player::PlayerSpeedSource;
use support::player_game::{Game, game_facing};

/// Facing south-east at rest; the sprint key and north-west ask for a turn of 180 degrees, which a sprint takes at 2.58 degrees an update.
const FACING_SOUTH_EAST: f64 = std::f64::consts::FRAC_PI_4;
const SPRINT_UPDATES: usize = 20;
const STOP_UPDATES: usize = 90;

/// What one update left: whether any node lived, the body angle and the three turn flags.
struct Update {
	nodes: bool,
	body: f64,
	flags: [bool; 3],
}

fn play() -> Option<Vec<Update>> {
	let mut game: Game = game_facing(PlayerSpeedSource::ClipTravel, FACING_SOUTH_EAST)?;
	for _ in 0..30 {
		game.tick();
	}
	game.keys("NW", false, true);
	let mut updates = Vec::new();
	for tick in 0..SPRINT_UPDATES + STOP_UPDATES {
		if tick == SPRINT_UPDATES {
			game.keys("", false, false);
		}
		game.tick();
		updates.push(Update {
			nodes: !game.nodes().is_empty(),
			body: game.body_degrees(),
			flags: [game.flag("isTurning"), game.flag("isTurning90"), game.flag("isTurningAround")],
		});
	}
	Some(updates)
}

/// The updates with no node, after the sprint ended.
fn empty_updates(updates: &[Update]) -> Vec<usize> {
	(SPRINT_UPDATES..updates.len()).filter(|&at| !updates[at].nodes).collect()
}

#[test]
fn the_sprint_stop_has_one_update_with_no_node_and_the_body_stands_still() {
	let Some(updates) = play() else {
		return;
	};
	let empty = empty_updates(&updates);
	assert_eq!(empty.len(), 1, "one update with no node, not a stretch: {empty:?}");
	let at = empty[0];
	assert_eq!(
		updates[at].body,
		updates[at - 1].body,
		"the body does not move in the update with no node"
	);
	assert_eq!(updates[at].flags, [true, true, true], "the flags are still up in it");
	assert_eq!(updates[at + 1].flags, [false, false, false], "the next update has the flags down");
	assert_eq!(updates[at + 1].body, updates[at].body, "and the body still stands");
	assert!(updates[at + 1].nodes, "the idle node is live in it");
}

#[test]
fn the_turn_goes_on_after_the_flags_are_worked_out_again() {
	let Some(updates) = play() else {
		return;
	};
	let at = empty_updates(&updates)[0];
	assert!(updates[at + 2].flags[0], "the turn flag is up again two updates after");
	assert_ne!(updates[at + 2].body, updates[at + 1].body, "and the body turns on");
}
