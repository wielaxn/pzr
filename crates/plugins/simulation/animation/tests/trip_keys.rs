//! What the keys do after a fence vault that ends in a trip (the stumble outcome), as the stock's real-key runs show it (player-traversal TV6,
//! TV28, TF8; spec/sim/player-traversal.md "After the stumble"): the keys stay held (case a), the run or sprint key is let go during the fall and
//! pressed again after the get-up (case b), every key is let go and pressed again (case c).

mod support;

use pz_actors::ecs::components::known_traits::KnownTraits;
use pz_animation::AnimationVariables;
use pz_core::local_config::oracle_install;
use pz_world::FlatWorld;
use pz_world::fake::{FlatObject, flat_catalog};
use support::player_game::{Game, game_in_world};

const SIDE: i32 = 100;
const FENCE_X: i32 = 30;
/// Updates after the stumble starts at which the keys are let go in the cases b and c.
const RELEASE_AFTER: usize = 12;
/// Updates run after control returns.
const AFTER_CONTROL: usize = 240;
/// The traits that make the stumble likely (clumsy, obese, very underweight, overweight add 70 percent).
const STUMBLY: [&str; 4] = ["base:clumsy", "base:obese", "base:veryunderweight", "base:overweight"];

fn world() -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog(&[
		("floor_0", &["solidfloor"], &[]),
		("fence_w_0", &["collideW", "HoppableW", "transparentW"], &["HoppableW"]),
	]));
	for y in 0..SIDE {
		for x in 0..SIDE {
			let mut objects = vec![FlatObject::plain("floor_0")];
			if x == FENCE_X {
				objects.push(FlatObject::plain("fence_w_0"));
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Case {
	Held,
	GaitKeyLetGo,
	EveryKeyLetGo,
}

/// What a trial saw, in updates counted from the first update in the vault state.
#[derive(Debug, Default)]
struct Timeline {
	/// The updates in the climb state, then in the get-up, then the update control was back.
	climb: usize,
	get_up: usize,
	control_back: usize,
	/// The state names, by update, from the vault's start.
	states: Vec<String>,
	/// The distance (tiles) the get-up moved the character.
	get_up_travel: f64,
	/// The speed (tiles a second) over the five updates before each of the last updates.
	speeds: Vec<f64>,
}

fn game_that_stumbles(
	sprint: bool,
	idle_updates: usize,
) -> Option<Game> {
	if oracle_install().is_err() {
		return None;
	}
	let mut game = game_in_world(pz_player::PlayerSpeedSource::ClipTravel, 0.0, world(), |_| {})?;
	{
		let mut traits = game.runner.world.get::<&mut KnownTraits>(game.player).expect("traits");
		STUMBLY.iter().for_each(|name| {
			traits.add(name);
		});
	}
	for _ in 0..idle_updates {
		game.tick();
	}
	game.keys("E", !sprint, sprint);
	Some(game)
}

fn outcome(game: &Game) -> String {
	game.runner
		.world
		.get::<&AnimationVariables>(game.player)
		.expect("variables")
		.text("ClimbFenceOutcome")
		.to_owned()
}

fn state_of(game: &Game) -> String {
	game.state().to_lowercase()
}

fn is_down(state: &str) -> bool {
	matches!(state, "climbfence" | "getup" | "knockeddown" | "falling" | "onground" | "collide")
}

/// Plays one trip, trying start delays until the draw is a stumble; None when there is no install.
fn trip(
	sprint: bool,
	case: Case,
) -> Option<Timeline> {
	for idle in 0..80 {
		let mut game = game_that_stumbles(sprint, idle)?;
		let reached = (0..2000).any(|_| {
			game.tick();
			state_of(&game) == "climbfence"
		});
		assert!(reached, "the character reaches the fence");
		if outcome(&game) != "fall" {
			continue;
		}
		return Some(play_out(game, sprint, case));
	}
	panic!("no stumble in 80 start delays");
}

fn play_out(
	mut game: Game,
	sprint: bool,
	case: Case,
) -> Timeline {
	let mut timeline = Timeline::default();
	let mut places: Vec<(f64, f64)> = Vec::new();
	let mut back_at = None;
	let mut get_up_from = None;
	let mut get_up_to = None;
	for since in 0..2000 {
		let state = state_of(&game);
		timeline.states.push(state.clone());
		places.push(game.place());
		match state.as_str() {
			"climbfence" => timeline.climb += 1,
			"getup" => {
				timeline.get_up += 1;
				get_up_from.get_or_insert(game.place());
				get_up_to = Some(game.place());
			}
			_ => {}
		}
		if case != Case::Held && since == RELEASE_AFTER {
			match case {
				Case::GaitKeyLetGo => game.keys("E", false, false),
				_ => game.keys("", false, false),
			}
		}
		if back_at.is_none() && since > RELEASE_AFTER + 5 && !is_down(&state) {
			back_at = Some(since);
			timeline.control_back = since;
			match case {
				Case::GaitKeyLetGo => game.keys("E", !sprint, sprint),
				Case::EveryKeyLetGo => game.keys("E", !sprint, sprint),
				Case::Held => {}
			}
		}
		if back_at.is_some_and(|at| since >= at + AFTER_CONTROL) {
			break;
		}
		game.tick();
	}
	if let (Some(a), Some(b)) = (get_up_from, get_up_to) {
		timeline.get_up_travel = (b.0 - a.0).hypot(b.1 - a.1);
	}
	for index in 5..places.len() {
		let (a, b) = (places[index - 5], places[index]);
		timeline.speeds.push((b.0 - a.0).hypot(b.1 - a.1) * 60.0 / 5.0);
	}
	timeline
}

/// The stock's runs (`tests/oracle/traversal/trip_keys.lua`, two sets of 12 trips with real keys): the updates in the climb state, the updates in
/// the get-up and the tiles it moved the character, by gait and case.
struct Stock {
	climb: usize,
	get_up: usize,
	travel: f64,
}

const STOCK_RUN_HELD: Stock = Stock {
	climb: 38,
	get_up: 37,
	travel: 1.01,
};
const STOCK_RUN_GAIT_KEY_LET_GO: Stock = Stock {
	climb: 38,
	get_up: 37,
	travel: 0.66,
};
const STOCK_RUN_EVERY_KEY_LET_GO: Stock = Stock {
	climb: 38,
	get_up: 69,
	travel: 0.36,
};
const STOCK_SPRINT_HELD: Stock = Stock {
	climb: 120,
	get_up: 37,
	travel: 0.56,
};
const STOCK_SPRINT_EVERY_KEY_LET_GO: Stock = Stock {
	climb: 120,
	get_up: 69,
	travel: 0.27,
};

fn check(
	sprint: bool,
	case: Case,
	stock: &Stock,
) {
	let Some(timeline) = trip(sprint, case) else {
		return;
	};
	let label = format!("{} {case:?}: {timeline:?}", if sprint { "sprint" } else { "run" });
	assert!(timeline.climb.abs_diff(stock.climb) <= 2, "the stumble clip: {label}");
	assert!(timeline.get_up.abs_diff(stock.get_up) <= 2, "the get-up is not instant: {label}");
	assert!((timeline.get_up_travel - stock.travel).abs() <= 0.1, "the get-up's travel: {label}");
	assert!(
		timeline.states.iter().any(|state| state == "getup"),
		"a stumble is always followed by the get-up: {label}"
	);
}

fn gait_after_get_up(
	sprint: bool,
	case: Case,
) -> Option<(String, f64)> {
	let timeline = trip(sprint, case)?;
	let back = timeline.control_back;
	let speed = timeline.speeds[(back + 100).min(timeline.speeds.len() - 1) - 5];
	Some((timeline.states[back + 1].clone(), speed))
}

#[test]
fn a_run_that_trips_gets_up_on_the_scramble_and_runs_on_with_the_keys_held() {
	check(false, Case::Held, &STOCK_RUN_HELD);
	let Some((state, speed)) = gait_after_get_up(false, Case::Held) else {
		return;
	};
	assert_eq!(state, "run", "the held run goes on at once after the get-up");
	assert!(speed > 3.5, "{speed:.2} tiles a second a second after the get-up");
}

#[test]
fn a_run_that_trips_gets_up_the_walking_way_when_the_run_key_was_let_go() {
	check(false, Case::GaitKeyLetGo, &STOCK_RUN_GAIT_KEY_LET_GO);
}

#[test]
fn a_run_that_trips_with_every_key_let_go_gets_up_in_place_slowly() {
	check(false, Case::EveryKeyLetGo, &STOCK_RUN_EVERY_KEY_LET_GO);
}

#[test]
fn a_sprint_that_trips_slides_gets_up_and_sprints_on_with_the_keys_held() {
	check(true, Case::Held, &STOCK_SPRINT_HELD);
	let Some((state, speed)) = gait_after_get_up(true, Case::Held) else {
		return;
	};
	assert!(state == "movement" || state == "sprint", "the get-up leaves for the walk and the sprint follows: {state}");
	assert!(speed > 4.5, "{speed:.2} tiles a second a second after the get-up");
}

#[test]
fn a_sprint_that_trips_with_every_key_let_go_gets_up_in_place_slowly() {
	check(true, Case::EveryKeyLetGo, &STOCK_SPRINT_EVERY_KEY_LET_GO);
}
