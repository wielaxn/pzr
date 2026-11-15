//! A run or sprint at a low fence vaults it on the install's animation data: the collision reports the blocked step, the player starts the
//! climb state in that update, the clips' travel carries the character along the fence's axis only, and a walker stops short (player-traversal
//! TV1 to TV7, TF7, TF8).

mod support;

use pz_animation::{ActionMachine, AnimationVariables};
use pz_core::local_config::oracle_install;
use pz_player::{Locomotion, PlayerSpeedSource};
use pz_world::FlatWorld;
use pz_world::fake::{FlatObject, flat_catalog};
use support::player_game::{Game, game_in_world};

const SIDE: i32 = 60;
const START: (f64, f64) = (10.5, 10.5);
const FENCE_X: i32 = 14;

/// What lies on the far side of the fence in a test world.
#[derive(Clone, Copy, PartialEq)]
enum Beyond {
	Grass,
	Water,
	NoFloor,
	Counter,
}

/// A floor with low fences on the west faces of the columns in `fences`, and `beyond` on the squares east of the first of them.
fn world_with_fences(
	fences: &[i32],
	beyond: Beyond,
) -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog(&[
		("floor_0", &["solidfloor"], &[]),
		("water_0", &["solidfloor", "water"], &[]),
		("counter_0", &["solidtrans"], &[]),
		("fence_w_0", &["collideW", "HoppableW", "transparentW"], &["HoppableW"]),
	]));
	for y in 0..SIDE {
		for x in 0..SIDE {
			let landing = fences.first().is_some_and(|first| x == *first);
			let mut objects = match (landing, beyond) {
				(true, Beyond::NoFloor) => Vec::new(),
				(true, Beyond::Water) => vec![FlatObject::plain("water_0")],
				_ => vec![FlatObject::plain("floor_0")],
			};
			if landing && beyond == Beyond::Counter {
				objects.push(FlatObject::plain("counter_0"));
			}
			if fences.contains(&x) {
				objects.push(FlatObject::plain("fence_w_0"));
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world
}

fn game_with_fences(
	fences: &[i32],
	beyond: Beyond,
) -> Option<Game> {
	if oracle_install().is_err() {
		return None;
	}
	game_in_world(PlayerSpeedSource::ClipTravel, 0.0, world_with_fences(fences, beyond), |_| {})
}

fn state(game: &Game) -> String {
	game.runner.world.get::<&ActionMachine>(game.player).expect("machine").0.current.to_lowercase()
}

fn vaulting(game: &Game) -> bool {
	state(game) == "climbfence"
}

fn variables(game: &Game) -> AnimationVariables {
	(*game.runner.world.get::<&AnimationVariables>(game.player).expect("variables")).clone()
}

fn the_vault_travel(game: &Game) -> bool {
	game.runner.world.get::<&Locomotion>(game.player).expect("locomotion").vault.is_some()
}

/// Ticks until the first update in the vault state, at most `limit` updates.
fn tick_until_vault(
	game: &mut Game,
	limit: usize,
) -> usize {
	for count in 1..=limit {
		game.tick();
		if vaulting(game) {
			return count;
		}
	}
	panic!("no vault in {limit} updates: at {:?}, state {}", game.place(), state(game));
}

/// The updates the vault state lasts, counting the entering update, and the places at its first and last update.
fn vault_length(game: &mut Game) -> (usize, (f64, f64), (f64, f64)) {
	let entry = game.place();
	let mut count = 0;
	while vaulting(game) {
		assert!(count < 60, "the vault never ended: {:?}", variables(game));
		game.tick();
		count += 1;
	}
	(count, entry, game.place())
}

#[test]
fn a_run_at_a_fence_vaults_along_its_axis_and_goes_on_running() {
	let Some(mut game) = game_with_fences(&[FENCE_X], Beyond::Grass) else {
		return;
	};
	game.keys("E", true, false);
	tick_until_vault(&mut game, 300);
	assert!(the_vault_travel(&game));
	assert_eq!(variables(&game).text("ClimbFenceOutcome"), "success");
	let (updates, entry, end) = vault_length(&mut game);
	assert!((26..=27).contains(&updates), "{updates} updates");
	assert!(
		f64::from(FENCE_X) - entry.0 > 0.4,
		"entered {:.3} short of the edge",
		f64::from(FENCE_X) - entry.0
	);
	assert_eq!(end.1, START.1, "the coordinate along the fence does not change");
	let past = end.0 - f64::from(FENCE_X);
	assert!((0.5..=1.1).contains(&past), "{past:.3} tile past the edge when the state ends");
	assert_eq!(state(&game), "run", "the gait goes on");
	assert!(!the_vault_travel(&game));
	game.tick();
	assert_eq!(game.facing_degrees().round(), 0.0);
}

#[test]
fn a_sprint_vaults_in_20_updates() {
	let Some(mut game) = game_with_fences(&[FENCE_X], Beyond::Grass) else {
		return;
	};
	game.keys("E", false, true);
	tick_until_vault(&mut game, 300);
	let (updates, _, end) = vault_length(&mut game);
	assert!((19..=20).contains(&updates), "{updates} updates");
	assert!((0.5..=1.2).contains(&(end.0 - f64::from(FENCE_X))));
	assert_eq!(state(&game), "sprint");
}

#[test]
fn a_walker_stops_short_of_the_fence_and_does_not_vault() {
	let Some(mut game) = game_with_fences(&[FENCE_X], Beyond::Grass) else {
		return;
	};
	game.keys("E", false, false);
	for _ in 0..600 {
		game.tick();
		assert!(!vaulting(&game), "a walk does not vault");
	}
	let short = f64::from(FENCE_X) - game.place().0;
	assert!((0.4..=0.55).contains(&short), "stopped {short:.3} tile short");
}

#[test]
fn a_run_at_a_fence_over_water_or_a_missing_floor_stops() {
	for beyond in [Beyond::Water, Beyond::NoFloor] {
		let Some(mut game) = game_with_fences(&[FENCE_X], beyond) else {
			return;
		};
		game.keys("E", true, false);
		for _ in 0..400 {
			game.tick();
			assert!(!vaulting(&game), "no vault onto water or nothing");
		}
		assert!(game.place().0 < f64::from(FENCE_X));
	}
}

#[test]
fn a_counter_beyond_gives_the_obstacle_outcome() {
	let Some(mut game) = game_with_fences(&[FENCE_X], Beyond::Counter) else {
		return;
	};
	game.keys("E", true, false);
	tick_until_vault(&mut game, 300);
	assert_eq!(variables(&game).text("ClimbFenceOutcome"), "obstacle");
}

#[test]
fn a_run_on_a_slant_of_one_direction_to_the_fence_still_vaults() {
	let Some(mut game) = game_with_fences(&[FENCE_X], Beyond::Grass) else {
		return;
	};
	game.keys("SE", true, false);
	let mut vaults = 0;
	for _ in 0..400 {
		game.tick();
		vaults += usize::from(vaulting(&game));
	}
	assert!(vaults > 0, "a run at a fence on a slant of one direction vaults");
}

#[test]
fn two_fences_in_a_row_are_two_separate_vaults() {
	let Some(mut game) = game_with_fences(&[FENCE_X, FENCE_X + 2], Beyond::Grass) else {
		return;
	};
	game.keys("E", true, false);
	let mut starts = Vec::new();
	let mut was = false;
	for tick in 0..400 {
		game.tick();
		let now = vaulting(&game);
		if now && !was {
			starts.push(tick);
		}
		was = now;
	}
	assert_eq!(starts.len(), 2, "{starts:?}");
	assert!(game.place().0 > f64::from(FENCE_X + 2));
}
