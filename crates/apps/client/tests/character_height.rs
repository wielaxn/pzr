//! The played character's drawn height on a stairs and in a fall, in the real game of the install (spec player-traversal TV23, TV24, PL-M4;
//! camera F1, F3): the place the picture draws the player at carries the height, the fraction of a level a stairs lifts it by and a fall
//! carries it through, and the camera follows it. Needs the local install; says so and passes without.

use std::time::Duration;

use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::play::{self, CameraFacts, Play, PlayInput};
use pz_core::local_config::oracle_install;
use pz_render_shared::projection::FollowedPosition;

const TICK: Duration = Duration::from_nanos(16_666_667);
/// The stairway of the stock's capture on the real map: it runs north in this column, its top piece is in row 10165 (player-traversal TV23).
const STAIRS_COLUMN: f64 = 10771.5;
const STAIRS_TOP_ROW: f64 = 10165.0;
/// Open grass where the first level has no floor: a character put at level 1 here falls to the ground.
const OPEN_GRASS: (f64, f64) = (10688.5, 9392.5);
/// A step of the shown height between two updates larger than this is a jump: a stairs lifts by under 0.02 an update and a fall by under 0.1.
const MOST_LEVELS_AN_UPDATE: f64 = 0.1;

fn game_at(at: FollowedPosition) -> Option<Box<dyn Play>> {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return None;
	}
	let run = Args::try_parse_from(["pz-client", "pzr", "play", "--no-animation"])
		.expect("arguments")
		.into_run()
		.expect("a run");
	Some(play::start(&run, at).expect("the game starts").expect("a single-player game"))
}

/// The heights the picture draws the character at after each of `updates` updates with `held` pressed.
fn shown_heights(
	game: &mut dyn Play,
	held: HeldDirections,
	updates: usize,
) -> Vec<f64> {
	(0..updates)
		.map(|_| {
			let place = game
				.step(PlayInput {
					held,
					gait: HeldGaitKeys::default(),
					elapsed: TICK,
					camera: CameraFacts::default(),
				})
				.expect("the player stands somewhere");
			place.shown().level
		})
		.collect()
}

/// The largest change of height between two updates.
fn largest_step(heights: &[f64]) -> f64 {
	heights.windows(2).map(|pair| (pair[1] - pair[0]).abs()).fold(0.0, f64::max)
}

#[test]
fn going_down_a_stairs_the_drawn_height_runs_down_through_the_fractions_without_a_jump() {
	let Some(mut game) = game_at(FollowedPosition {
		x: STAIRS_COLUMN,
		y: STAIRS_TOP_ROW - 1.5,
		level: 1.0,
	}) else {
		return;
	};
	// south on the screen is down and left held together
	let south = HeldDirections {
		up: false,
		down: true,
		left: true,
		right: false,
	};
	let heights = shown_heights(game.as_mut(), south, 400);
	assert_eq!(heights[0], 1.0, "the descent starts on the upper floor");
	assert!(
		heights.iter().any(|&h| h > 0.2 && h < 0.8),
		"the stairs lift the drawn character by a fraction: {heights:?}"
	);
	assert!(
		largest_step(&heights) < 0.02,
		"a stairs is drawn without a jump: step {}",
		largest_step(&heights)
	);
	assert!(heights.windows(2).all(|pair| pair[1] <= pair[0] + 1e-9), "the descent only goes down");
	assert!(heights.last().is_some_and(|&h| h.abs() < 1e-9), "the descent ends on the lower floor");
}

#[test]
fn in_a_fall_the_drawn_height_is_the_integrated_drop_and_ends_on_the_floor() {
	let Some(mut game) = game_at(FollowedPosition {
		x: OPEN_GRASS.0,
		y: OPEN_GRASS.1,
		level: 1.0,
	}) else {
		return;
	};
	let still = HeldDirections::default();
	let heights = shown_heights(game.as_mut(), still, 60);
	// TV24: a fall of one level takes 38 updates; the first update drops 0.0007 and the speed grows under the fall's acceleration. The picture
	// draws the character one update behind the game (D050), so the drop shows from the second update.
	assert!(heights[1] < 1.0 && heights[1] > 0.99, "the first update of the fall: {}", heights[1]);
	assert!(
		heights.iter().any(|&h| h > 0.2 && h < 0.8),
		"the fall is drawn through the heights between: {heights:?}"
	);
	assert!(largest_step(&heights) < MOST_LEVELS_AN_UPDATE, "a fall is drawn without a jump");
	let landed = heights.iter().position(|&h| h == 0.0).expect("the fall lands");
	assert!((37..=40).contains(&(landed + 1)), "landed in update {}: {heights:?}", landed + 1);
	assert!(heights[landed..].iter().all(|&h| h == 0.0), "the character stays on the floor");
}
