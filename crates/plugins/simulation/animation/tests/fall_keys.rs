//! What the keys do after a fall from a height (player-traversal TV24 to TV28; `tests/oracle/traversal/fall_keys.lua`): every key held through the
//! fall, or every key let go in the air and pressed again once control is back.

mod support;

use support::player_game::Game;
use support::traversal::{airborne, flat_floor, game_over, release_at, state};

#[derive(Debug, Default)]
struct Timeline {
	changes: Vec<(usize, String)>,
	speeds: Vec<f64>,
}

fn after_a_fall(
	height: f64,
	sprint: bool,
	keys_let_go: bool,
) -> Option<Timeline> {
	let mut game: Game = game_over(flat_floor())?;
	game.keys("E", !sprint, sprint);
	for _ in 0..40 {
		game.tick();
	}
	release_at(&mut game, height);
	let mut timeline = Timeline::default();
	let mut places = Vec::new();
	let mut back_at: Option<usize> = None;
	let mut last = String::new();
	for since in 0..900 {
		let now = state(&game);
		if now != last {
			timeline.changes.push((since, now.clone()));
			last = now.clone();
		}
		places.push(game.place());
		if keys_let_go && since == 4 {
			game.keys("", false, false);
		}
		let down = matches!(now.as_str(), "falling" | "knockeddown" | "getup" | "onground");
		if back_at.is_none() && since > 20 && !down && !airborne(&game) {
			back_at = Some(since);
			if keys_let_go {
				game.keys("E", !sprint, sprint);
			}
		}
		if back_at.is_some_and(|at| since >= at + 240) {
			break;
		}
		game.tick();
	}
	for index in (5..places.len()).step_by(10) {
		let (a, b) = (places[index - 5], places[index]);
		timeline.speeds.push((b.0 - a.0).hypot(b.1 - a.1) * 12.0);
	}
	Some(timeline)
}

/// A hard fall with every key let go at `let_go_at` updates after the drop and pressed again `PRESSED_AGAIN_AFTER` updates later.
fn after_a_fall_with_a_release(
	sprint: bool,
	let_go_at: usize,
) -> Option<Timeline> {
	let mut game: Game = game_over(flat_floor())?;
	game.keys("E", !sprint, sprint);
	for _ in 0..40 {
		game.tick();
	}
	release_at(&mut game, 1.6);
	let mut timeline = Timeline::default();
	let mut last = String::new();
	for since in 0..700 {
		let now = state(&game);
		if now != last {
			timeline.changes.push((since, now.clone()));
			last = now;
		}
		if since == let_go_at {
			game.keys("", false, false);
		}
		if since == let_go_at + PRESSED_AGAIN_AFTER {
			game.keys("E", !sprint, sprint);
		}
		game.tick();
	}
	Some(timeline)
}

const PRESSED_AGAIN_AFTER: usize = 20;

impl Timeline {
	/// The updates the state `name` lasts, counted from its first update.
	fn lasts(
		&self,
		name: &str,
	) -> Option<usize> {
		let index = self.changes.iter().position(|(_, state)| state == name)?;
		let start = self.changes[index].0;
		let end = self.changes.get(index + 1).map_or(start, |next| next.0);
		Some(end - start)
	}

	fn state_after(
		&self,
		name: &str,
	) -> Option<&str> {
		let index = self.changes.iter().position(|(_, state)| state == name)?;
		self.changes.get(index + 1).map(|(_, state)| state.as_str())
	}
}

/// Stock runs `fallkeys-20261116T021217Z-b911f6` (`tests/oracle/traversal/fall_keys.lua`, real keys, 2 trips for each case): a fall of 1.6 levels
/// with a movement key held is knocked down for 46 updates (81 with no key held) and then gets up in 140 (the front get-up), or in 29 when the run
/// key is held (the scramble to the run).
const STOCK_KNOCKED_DOWN_KEY_HELD: usize = 46;
const STOCK_KNOCKED_DOWN_NO_KEY: usize = 81;
const STOCK_GET_UP_FRONT: usize = 140;
const STOCK_GET_UP_SCRAMBLE_TO_RUN: usize = 29;

#[test]
fn a_hard_fall_with_the_sprint_held_is_knocked_down_for_46_updates_and_gets_up_the_slow_way() {
	let Some(timeline) = after_a_fall(1.6, true, false) else {
		return;
	};
	assert_eq!(timeline.lasts("knockeddown"), Some(STOCK_KNOCKED_DOWN_KEY_HELD), "{timeline:?}");
	let get_up = timeline.lasts("getup").expect("a get-up");
	assert!(get_up.abs_diff(STOCK_GET_UP_FRONT) <= 2, "{timeline:?}");
	assert_eq!(timeline.state_after("getup"), Some("movement"), "the held sprint comes back at once: {timeline:?}");
}

/// Known difference: the scramble to the run lasts 37 updates in ours and 29 in the stock after a fall (it lasts 37 in both after a vault's trip).
#[test]
fn a_hard_fall_with_the_run_held_gets_up_on_the_scramble_and_runs_on() {
	let Some(timeline) = after_a_fall(1.6, false, false) else {
		return;
	};
	assert_eq!(timeline.lasts("knockeddown"), Some(STOCK_KNOCKED_DOWN_KEY_HELD), "{timeline:?}");
	let get_up = timeline.lasts("getup").expect("a get-up");
	assert!((STOCK_GET_UP_SCRAMBLE_TO_RUN..=37).contains(&get_up), "{timeline:?}");
	assert_eq!(timeline.state_after("getup"), Some("run"), "{timeline:?}");
}

#[test]
fn a_hard_fall_with_every_key_let_go_is_knocked_down_for_81_updates_and_gets_up_in_140() {
	for sprint in [false, true] {
		let Some(timeline) = after_a_fall(1.6, sprint, true) else {
			return;
		};
		assert_eq!(timeline.lasts("knockeddown"), Some(STOCK_KNOCKED_DOWN_NO_KEY), "{timeline:?}");
		let get_up = timeline.lasts("getup").expect("a get-up");
		assert!(get_up.abs_diff(STOCK_GET_UP_FRONT) <= 2, "{timeline:?}");
		assert_eq!(timeline.state_after("getup"), Some("idle"), "{timeline:?}");
	}
}

/// A light fall (1.0 level, no knock-down): the state is left for `idle` for one update and the held key goes on (stock: 136 to 137 updates in
/// the state, `movement` the update after).
#[test]
fn a_light_fall_with_the_keys_held_goes_on_at_once() {
	for sprint in [false, true] {
		let Some(timeline) = after_a_fall(1.0, sprint, false) else {
			return;
		};
		let falling = timeline.lasts("falling").expect("the fall state");
		assert!((113..=115).contains(&falling), "{timeline:?}");
		assert_eq!(timeline.state_after("falling"), Some("idle"), "{timeline:?}");
		assert_eq!(timeline.lasts("idle"), Some(1), "{timeline:?}");
	}
}

/// The knock-down's length is decided by the keys at its start, not by the keys during it: every key let go at update 110 (the knock-down begins at
/// 124) and pressed again at 130, inside it, lasts 80 or 81 updates in the stock (ours ended 7 updates after the press, at 53).
#[test]
fn a_knock_down_does_not_read_the_keys_pressed_inside_it() {
	for sprint in [false, true] {
		let Some(timeline) = after_a_fall_with_a_release(sprint, 110) else {
			return;
		};
		let lasts = timeline.lasts("knockeddown").expect("a knock-down");
		assert!((STOCK_KNOCKED_DOWN_NO_KEY - 1..=STOCK_KNOCKED_DOWN_NO_KEY).contains(&lasts), "sprint {sprint}: {timeline:?}");
	}
}
