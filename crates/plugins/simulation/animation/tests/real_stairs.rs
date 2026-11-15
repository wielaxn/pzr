//! The stairway of the stock's capture, on the install's real map: the player goes down it at three gaits as the captured player does
//! (player-traversal TV23; the stairway runs north in column 10771, its top piece in row 10165, the foot ends in a wall).

mod support;

use pz_core::local_config::{oracle_install, repo_root};
use pz_player::PlayerSpeedSource;
use pz_world::{ErosionSetup, SquareArea, Terrain, WorldBuilder, WorldLoad, WorldRecipe};
use support::player_game::{Game, game_in_terrain};
use support::traversal::{height, level, place, state};

const COLUMN: i32 = 10771;
const TOP_ROW: i32 = 10165;

fn real_game() -> Option<Game> {
	let install = oracle_install().ok()?;
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = std::path::PathBuf::from("/nonexistent/draw-table.bin");
	let mut map = WorldBuilder::build(WorldRecipe::new(&install, setup)).ok()?;
	map.ensure_area(SquareArea::around(COLUMN, TOP_ROW, 30));
	game_in_terrain(PlayerSpeedSource::ClipTravel, 0.0, Terrain::new(map), |_| {})
}

/// What a descent did: per update the state, the place and the height.
struct Descent {
	states: Vec<String>,
	places: Vec<(f64, f64)>,
	heights: Vec<f64>,
}

fn descend(
	run: bool,
	sprint: bool,
	ticks: usize,
) -> Option<Descent> {
	let mut game = real_game()?;
	place(
		&mut game,
		(f64::from(COLUMN) + 0.5, f64::from(TOP_ROW) - 1.5, 1),
		std::f64::consts::FRAC_PI_2,
	);
	game.keys("S", run, sprint);
	let mut descent = Descent {
		states: Vec::new(),
		places: Vec::new(),
		heights: Vec::new(),
	};
	for _ in 0..ticks {
		game.tick();
		descent.states.push(state(&game));
		descent.places.push(game.place());
		descent.heights.push(height(&game));
	}
	assert_eq!(level(&game), 0, "the descent ends on the lower level");
	Some(descent)
}

/// The height of the stair at a place along it (PL-M4), for the rows 10165 (top) to 10167 (bottom) going north.
fn expected_height(y: f64) -> Option<f64> {
	let piece = y.floor() as i32 - TOP_ROW;
	let (low, high) = [(0.7666, 1.0), (0.4333, 0.7666), (0.01, 0.4333)]
		.get(usize::try_from(piece).ok()?)
		.copied()?;
	Some(low + (high - low) * (1.0 - (y - y.floor())))
}

/// TV23 (measured on this stairway): the steady speeds going down are 1.641 tile/s walking and 3.984 sprinting, within 3 percent, and the
/// height follows the place within 0.01.
#[test]
fn the_real_stairway_is_walked_down_at_the_captured_speeds_and_heights() {
	for (run, sprint, wanted) in [(false, false, 1.641), (false, true, 3.984)] {
		let Some(descent) = descend(run, sprint, 400) else {
			return;
		};
		let on_stairs = |k: usize| descent.heights[k] > 0.1 && descent.heights[k] < 0.9;
		let first = (0..descent.heights.len()).find(|&k| on_stairs(k)).expect("went down");
		let last =
			(first..descent.heights.len()).take_while(|&k| on_stairs(k)).last().expect("stairs");
		let along = (descent.places[last].1 - descent.places[first].1).abs();
		let speed = along / ((last - first) as f64 / 60.0);
		assert!((speed / wanted - 1.0).abs() < 0.03, "{wanted}: {speed:.3} tile/s");
		for k in first..=last {
			let expected = expected_height(descent.places[k].1).expect("on the stairs");
			assert!(
				(descent.heights[k] - expected).abs() < 0.01,
				"y {:.3}: z {:.4} against {expected:.4}",
				descent.places[k].1,
				descent.heights[k]
			);
		}
	}
}

/// TF16, TV23 (measured: `collide` 77 updates, then `getup` 113): a sprint down the stairs runs into the wall at the foot and is thrown back
/// 0.94 to 0.99 tile up the stair; a walk or a run only stops.
#[test]
fn a_sprint_into_the_wall_at_the_foot_of_the_stairs_throws_the_player_back_and_it_gets_up() {
	let Some(descent) = descend(false, true, 400) else {
		return;
	};
	let start =
		descent.states.iter().position(|state| state == "collide").expect("the collision state");
	let collide = descent.states[start..].iter().take_while(|state| *state == "collide").count();
	assert!((75..=80).contains(&collide), "collide {collide} updates");
	let get_up =
		descent.states[start + collide..].iter().take_while(|state| *state == "getup").count();
	assert!((110..=116).contains(&get_up), "getup {get_up} updates");
	let thrown = descent.places[start].1 - descent.places.last().expect("places").1;
	println!("collide {collide}, getup {get_up}, thrown {thrown:.3}");
	assert!(thrown.abs() > 0.5, "thrown back {thrown:.3}");
	for (run, sprint) in [(false, false), (true, false)] {
		let descent = descend(run, sprint, 300).expect("the map");
		assert!(
			!descent.states.iter().any(|state| state == "collide"),
			"a walk or a run does not fall"
		);
	}
}
