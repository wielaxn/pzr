//! A character released above a floor falls, lands and gets up on the install's animation data: the airborne times, the state it is in,
//! the landing's slide and how long the get-up takes (player-traversal TF1, TF2, TV24 to TV27).

mod support;

use support::player_game::Game;
use support::traversal::{
	airborne, flat_floor, game_over, level, place, release_at, roof_with_an_edge, state, variables,
};

/// What a fall from `height` did: the updates in the air, the first update in the state `falling`, the places before and after, and the
/// states of every update.
struct Fall {
	airborne_updates: usize,
	first_falling: Option<usize>,
	states: Vec<String>,
	start: (f64, f64),
}

fn fall_from(
	height: f64,
	ticks: usize,
) -> Option<(Fall, Game)> {
	let mut game = game_over(flat_floor())?;
	release_at(&mut game, height);
	let start = game.place();
	let mut fall = Fall {
		airborne_updates: 0,
		first_falling: None,
		states: Vec::new(),
		start,
	};
	for tick in 1..=ticks {
		game.tick();
		let now = state(&game);
		if now == "falling" && fall.first_falling.is_none() {
			fall.first_falling = Some(tick);
		}
		fall.states.push(now);
		if fall.airborne_updates == 0 && !airborne(&game) {
			fall.airborne_updates = tick;
		}
	}
	Some((fall, game))
}

impl Fall {
	/// The updates a state lasts from the first update after `from` in which it holds, as `(start, length)`.
	fn run_of(
		&self,
		name: &str,
	) -> Option<(usize, usize)> {
		let start = self.states.iter().position(|state| state == name)?;
		let length = self.states[start..].iter().take_while(|state| *state == name).count();
		Some((start + 1, length))
	}
}

/// TV24 (measured): the airborne times of the heights 0.4 to 2.6 are 24, 30, 38, 48, 54 and 62 updates, 66 at 3.0.
#[test]
fn the_airborne_updates_are_the_measured_ones() {
	for (height, updates) in
		[(0.4, 24), (0.6, 30), (1.0, 38), (1.6, 48), (2.0, 54), (2.6, 62), (3.0, 66)]
	{
		let Some((fall, _)) = fall_from(height, 80) else {
			return;
		};
		assert_eq!(fall.airborne_updates, updates, "a fall from {height}");
	}
}

/// TV24: the state `falling` starts 22 updates after the first update below the start: the 23rd update of the fall; a fall of 0.4 is in
/// it for two updates before the landing's.
#[test]
fn the_falling_state_begins_in_the_23rd_update_and_the_short_fall_has_a_moment_of_it() {
	let Some((fall, _)) = fall_from(2.0, 60) else {
		return;
	};
	assert_eq!(fall.first_falling, Some(23));
	let Some((short, _)) = fall_from(0.4, 40) else {
		return;
	};
	assert_eq!(short.first_falling, Some(23));
}

/// TV25 (measured at 0.6 and 1.0): from the landing to `idle` 97 or 98 updates; the character is not knocked down and moves 0.02 to 0.03
/// tile.
#[test]
fn a_light_fall_ends_standing_97_updates_after_the_landing_without_a_knock_down() {
	let Some((fall, game)) = fall_from(1.0, 200) else {
		return;
	};
	let landing = fall.airborne_updates;
	let idle_from = fall
		.states
		.iter()
		.enumerate()
		.skip(landing)
		.find(|(_, state)| *state == "idle")
		.map(|(tick, _)| tick + 1);
	let standing = idle_from.expect("idle after the landing") - landing;
	assert!((92..=103).contains(&standing), "idle {standing} updates after the landing");
	assert!(fall.run_of("knockeddown").is_none());
	let end = game.place();
	assert!((end.0 - fall.start.0).hypot(end.1 - fall.start.1) < 0.1);
	let _ = variables(&game);
}

/// The updates from the landing to the first update of `state` and the updates it lasts.
fn after_landing(
	fall: &Fall,
	name: &str,
) -> Option<(i64, usize)> {
	fall.run_of(name).map(|(start, length)| (start as i64 - fall.airborne_updates as i64, length))
}

fn slide(
	fall: &Fall,
	game: &Game,
) -> (f64, f64) {
	let end = game.place();
	(end.0 - fall.start.0, end.1 - fall.start.1)
}

/// TV26 (measured at 1.6 and 2.0): after the landing `falling` goes on for 75 updates, `knockeddown` 81 updates, `getup` 140 or 141, and
/// the landing to standing takes 296 or 297 updates; in the first 42 updates the landing clip slides the character 1.10 to 1.16 tiles
/// along its facing (east here).
#[test]
fn a_hard_fall_knocks_the_character_down_slides_it_along_its_facing_and_it_gets_up() {
	for height in [1.6, 2.0] {
		let Some((fall, game)) = fall_from(height, 420) else {
			return;
		};
		let (knocked_at, knocked_for) = after_landing(&fall, "knockeddown").expect("knocked down");
		assert!(
			(70..=80).contains(&knocked_at),
			"{height}: knocked down {knocked_at} updates after the landing"
		);
		assert!((76..=86).contains(&knocked_for), "{height}: knocked down for {knocked_for}");
		let (get_up_at, get_up_for) = after_landing(&fall, "getup").expect("got up");
		assert!(
			(get_up_at - knocked_at - knocked_for as i64).abs() <= 1,
			"{height}: get-up follows the knock-down"
		);
		assert!((135..=146).contains(&get_up_for), "{height}: got up for {get_up_for}");
		let standing = (get_up_at + get_up_for as i64) as usize;
		assert!(
			(291..=302).contains(&standing),
			"{height}: standing {standing} updates after the landing"
		);
		assert_eq!(state(&game), "idle");
		let (east, south) = slide(&fall, &game);
		let along = east.hypot(south);
		assert!((1.05..=1.21).contains(&along), "{height}: slid {along:.3}");
		assert!(
			east > 1.0 && south.abs() < 0.05,
			"the slide is along the facing: ({east:.3}, {south:.3})"
		);
	}
}

/// TV27 (measured at 2.6 and 3.0): `idle` 87 updates after the landing, no knock-down, no slide.
#[test]
fn a_severe_fall_ends_standing_87_updates_after_the_landing_without_a_knock_down_or_a_slide() {
	for height in [2.6, 3.0] {
		let Some((fall, game)) = fall_from(height, 200) else {
			return;
		};
		assert!(fall.run_of("knockeddown").is_none(), "{height}: no knock-down");
		let idle = fall
			.states
			.iter()
			.enumerate()
			.skip(fall.airborne_updates)
			.find(|(_, state)| *state == "idle")
			.map(|(tick, _)| tick + 1 - fall.airborne_updates);
		let idle = idle.expect("idle after the landing");
		assert!((82..=92).contains(&idle), "{height}: idle {idle} updates after the landing");
		let (east, south) = slide(&fall, &game);
		assert!(east.hypot(south) < 0.05, "{height}: slid ({east:.3}, {south:.3})");
	}
}

/// The landing flags are put away with the get-up: a second fall lands like the first.
#[test]
fn a_second_fall_after_a_get_up_lands_like_the_first() {
	let Some((_, mut game)) = fall_from(2.0, 420) else {
		return;
	};
	assert_eq!(state(&game), "idle");
	release_at(&mut game, 2.0);
	let mut states = Vec::new();
	for _ in 0..140 {
		game.tick();
		states.push(state(&game));
	}
	assert!(states.iter().any(|state| state == "knockeddown"), "knocked down again");
}

/// TF1: a character that runs off the edge of a roof has no floor under it, falls the level to the ground below and lands (light).
#[test]
fn a_run_off_the_edge_of_a_roof_falls_one_level_and_lands() {
	let Some(mut game) = game_over(roof_with_an_edge(14)) else {
		return;
	};
	place(&mut game, (10.5, 10.5, 1), 0.0);
	game.keys("E", true, false);
	let mut states = Vec::new();
	let mut was_airborne = false;
	for _ in 0..200 {
		game.tick();
		was_airborne |= airborne(&game);
		states.push(state(&game));
	}
	assert!(was_airborne, "it fell off the roof");
	assert!(states.iter().any(|state| state == "falling"));
	assert_eq!(level(&game), 0, "it landed on the ground");
	assert!(!variables(&game).flag("bFalling"));
}
