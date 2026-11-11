//! Two held keys let go one after the other, on open ground (the owner's report of 2026-11-10: a second of jitter and then a stop when a
//! sprinting or running player lets go of both keys of a diagonal): the keys of south, then the single key of south-east or south-west, then
//! none, at gaps of 1 to 12 updates.
//!
//! What the stock does, from its own logs (`core-c` of `player_motion`): letting go of one key is a turn to the key that stays and the player
//! goes on at its speed (`turn_run_d_w`: the step stays 4.23 tiles a second through a turn of 90 degrees, the `turning` layer holds no node).
//! Letting go of the last key while the body is still turning plays the turn-in-place clip of the idle state: the sprint's step falls from
//! 5.2 to 0.17 tiles a second in six updates (`stop_sprint_d`, updates 120 to 126), stays near 0.13 for ten, climbs back to 4 by update 141 as
//! the clip fades and slides on to rest at update 178. That hitch is the stock's, so the faithful profile keeps it; the smooth stop (Q310)
//! leaves it out.

mod support;

use pz_player::{PlayerSpeedSource, SmoothStop};
use support::player_game::{Game, game_facing};

const SOUTH: &str = "S";
const SOUTH_EAST: &str = "SE";
const SOUTH_WEST: &str = "SW";
/// The body faces south at the start, so the first keys ask for no turn.
const FACING_SOUTH: f64 = std::f64::consts::FRAC_PI_2;
/// Updates the first keys are held: the gait is steady by then.
const HOLD: usize = 70;
const GAPS: [usize; 6] = [0, 1, 3, 6, 9, 12];
const STOP_UPDATES: usize = 150;
/// The brief's bound for a single update's step against its neighbours'.
const SPIKE_RATIO: f64 = 1.5;
/// Steps below this (tiles a second) are standing for the spike test.
const MOVING: f64 = 0.3;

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
}

/// One run: the speed of every update (tiles a second) from the first key press, the update the keys changed and the one they all went up.
struct Run {
	speeds: Vec<f64>,
	first_release: usize,
	last_release: usize,
	nodes_after_last_release: Vec<String>,
}

fn play(
	gait: Gait,
	staying: &str,
	gap: usize,
	smooth_stop: bool,
) -> Option<Run> {
	let mut game: Game = game_facing(PlayerSpeedSource::ClipTravel, FACING_SOUTH)?;
	*game.runner.resources.write::<SmoothStop>().expect("the smooth stop") =
		SmoothStop(smooth_stop);
	for _ in 0..30 {
		game.tick();
	}
	let (run, sprint) = gait.keys();
	let mut speeds = Vec::new();
	let mut last = game.place();
	let mut step = |game: &mut Game, speeds: &mut Vec<f64>| {
		game.tick();
		let place = game.place();
		speeds.push((place.0 - last.0).hypot(place.1 - last.1) * 60.0);
		last = place;
	};
	game.keys(SOUTH, run, sprint);
	for _ in 0..HOLD {
		step(&mut game, &mut speeds);
	}
	let first_release = speeds.len();
	game.keys(staying, run, sprint);
	for _ in 0..gap {
		step(&mut game, &mut speeds);
	}
	let last_release = speeds.len();
	game.keys("", run, sprint);
	let mut nodes_after_last_release = Vec::new();
	for _ in 0..STOP_UPDATES {
		step(&mut game, &mut speeds);
		nodes_after_last_release.push(game.nodes());
	}
	Some(Run {
		speeds,
		first_release,
		last_release,
		nodes_after_last_release,
	})
}

fn distance(speeds: &[f64]) -> f64 {
	speeds.iter().sum::<f64>() / 60.0
}

/// The updates whose step is more than the ratio above the larger of the steps either side of it.
fn spikes(speeds: &[f64]) -> Vec<usize> {
	(1..speeds.len() - 1)
		.filter(|&i| {
			let neighbours = speeds[i - 1].max(speeds[i + 1]);
			speeds[i] > MOVING && speeds[i] > SPIKE_RATIO * neighbours
		})
		.collect()
}

#[test]
fn no_update_steps_further_than_one_and_a_half_times_its_neighbours_in_any_release_order() {
	for smooth_stop in [false, true] {
		for gait in Gait::ALL {
			for staying in [SOUTH_EAST, SOUTH_WEST] {
				for gap in GAPS {
					let Some(run) = play(gait, staying, gap, smooth_stop) else {
						return;
					};
					let found = spikes(&run.speeds[run.first_release - 5..]);
					assert!(
						found.is_empty(),
						"{gait:?} {staying} gap {gap} smooth {smooth_stop}: spikes at {found:?}"
					);
				}
			}
		}
	}
}

#[test]
fn letting_go_of_one_key_keeps_the_player_travelling_at_its_gait_while_the_body_turns() {
	for smooth_stop in [false, true] {
		for gait in Gait::ALL {
			for staying in [SOUTH_EAST, SOUTH_WEST] {
				for gap in [3, 6, 9, 12] {
					let Some(run) = play(gait, staying, gap, smooth_stop) else {
						return;
					};
					let steady = run.speeds[run.first_release - 1];
					let lowest = run.speeds[run.first_release..run.last_release]
						.iter()
						.fold(f64::MAX, |a, b| a.min(*b));
					assert!(
						lowest > 0.95 * steady,
						"{gait:?} {staying} gap {gap} smooth {smooth_stop}: the speed fell from {steady:.2} to {lowest:.2} at the first release"
					);
				}
			}
		}
	}
}

/// The stock's hitch at the last release, seen as the stock's step did: a collapse to a crawl within a few updates, ten updates of crawl,
/// then the speed back above half the gait's before the slide to rest.
#[test]
fn the_faithful_player_stops_dead_and_slides_on_when_the_last_key_goes_up_during_a_turn() {
	let Some(run) = play(Gait::Sprint, SOUTH_EAST, 1, false) else {
		return;
	};
	let steady = run.speeds[run.first_release - 1];
	let after = &run.speeds[run.last_release..];
	let collapse = after.iter().position(|speed| *speed < 0.5).expect("the speed collapses");
	assert!(collapse <= 8, "the collapse took {collapse} updates (the stock's: 6)");
	let crawl = after[collapse..].iter().take_while(|speed| **speed < 0.5).count();
	assert!((6..=14).contains(&crawl), "{crawl} updates of crawl (the stock's: about 10)");
	let back = after[collapse + crawl..].iter().cloned().fold(0.0, f64::max);
	assert!(
		back > 0.6 * steady,
		"the slide came back to {back:.2} of {steady:.2} (the stock's: 4 of 5.2)"
	);
	assert!(
		run.nodes_after_last_release.iter().any(|nodes| nodes.contains("turn_idle_90")),
		"the idle turn clip plays"
	);
}

#[test]
fn with_the_smooth_stop_the_player_glides_to_rest_as_far_as_a_straight_stop_goes() {
	for (gait, straight_stop) in [(Gait::Run, 1.74), (Gait::Sprint, 3.44)] {
		for staying in [SOUTH_EAST, SOUTH_WEST] {
			for gap in GAPS {
				let Some(run) = play(gait, staying, gap, true) else {
					return;
				};
				let after = &run.speeds[run.last_release..];
				let gliding = after.windows(2).all(|pair| pair[1] <= pair[0] + 0.05);
				assert!(
					gliding,
					"{gait:?} {staying} gap {gap}: the speed rose again after the last key"
				);
				assert!(
					run.nodes_after_last_release
						.iter()
						.all(|nodes| !nodes.contains("turn_idle_90")),
					"{gait:?} {staying} gap {gap}: the idle turn clip played"
				);
				// the stock's stop from a steady run is 1.74 tiles in 41 updates and from a steady sprint 3.44 (golden `start_run_a`, `reversal_sprint_da`)
				let stopped = distance(after);
				assert!(
					(stopped - straight_stop).abs() < 0.08 * straight_stop,
					"{gait:?} {staying} gap {gap}: stopped in {stopped:.2} tiles, a straight stop is {straight_stop}"
				);
			}
		}
	}
}
