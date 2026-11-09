//! Aiming through the scheduler: the player faces the mouse point at once and its body turns after it, walks at the strafe speeds whatever the
//! run and sprint keys say, and publishes the variables the strafe clips read (spec player-locomotion PL-A1 to PL-A3, PL-T1, PL-T2, PL-T5, PL-T6;
//! client-rates G5). The app has no animation plugin, so the aiming player moves by the table of the stock's aiming grid
//! (`spec/data/aim-speed-by-angle.tsv`) with the stock's short start and stop (player-aiming AIM-S6, AIM-S8). The measured speeds are those
//! of the stock client's aim stretches at the two facings (0.9944 and 0.7458 at the screen-up facing; 0.9153, 0.7457 and 0.7351 at the
//! screen-right facing, which the table's straight lines between its rows give within 5 percent).

mod support;

use support::{PlayerApp, compass, floor_with};

use pz_actors::placement::Facing;
use pz_entities::{Executor, Runner};
use pz_player::logic::gait::Gait;
use pz_player::logic::turning::shortest_turn;
use pz_player::{Aiming, BodyTurn, Locomotion, PlayerAim, StrafeVariables};

const START: (f64, f64) = (30.5, 30.5);
const TICK_RATE: f64 = 60.0;
/// The facing of the stock's "mouse above the player" aim stretches: north-west on the screen.
const SCREEN_UP: f64 = -135.0;
/// The facing the stock's "mouse to the right" aim stretches settled at: 16.55 degrees from the screen diagonal north-east.
const SCREEN_RIGHT: f64 = -28.453_949;

fn app() -> PlayerApp {
	PlayerApp::new(floor_with(&[]), START).at_rate(TICK_RATE)
}

/// The world point `distance` squares from the player's start in the direction `degrees`.
fn point_toward(
	degrees: f64,
	distance: f64,
) -> (f64, f64) {
	point_from(START, degrees, distance)
}

fn point_from(
	from: (f64, f64),
	degrees: f64,
	distance: f64,
) -> (f64, f64) {
	let radians = degrees.to_radians();
	(from.0 + radians.cos() * distance, from.1 + radians.sin() * distance)
}

fn aim_at(
	app: &mut PlayerApp,
	point: Option<(f64, f64)>,
) {
	*app.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim {
		held: true,
		point,
		..PlayerAim::default()
	};
}

fn stop_aiming(app: &mut PlayerApp) {
	*app.runner.resources.write::<PlayerAim>().expect("the aim") = PlayerAim::default();
}

fn facing(app: &PlayerApp) -> f64 {
	app.runner.world.get::<&Facing>(app.player).expect("a facing").0
}

fn body_angle(app: &PlayerApp) -> f64 {
	app.runner.world.get::<&BodyTurn>(app.player).expect("a body").0.angle
}

fn strafe(app: &PlayerApp) -> StrafeVariables {
	*app.runner.world.get::<&StrafeVariables>(app.player).expect("strafe variables")
}

fn gait(app: &PlayerApp) -> Option<Gait> {
	app.runner.world.get::<&Locomotion>(app.player).expect("locomotion").gait
}

/// Aims at `degrees`, settles the body on it, then holds `key` (with the run and sprint keys if asked) and measures the steady speed over
/// the ground between the second and fourth second.
fn strafe_speed(
	facing_degrees: f64,
	key: &str,
	run: bool,
	sprint: bool,
) -> f64 {
	let mut app = app();
	aim_at(&mut app, Some(point_toward(facing_degrees, 6.0)));
	for _ in 0..60 {
		app.tick();
	}
	assert!(
		shortest_degrees(body_angle(&app).to_degrees(), facing_degrees).abs() < 1.0,
		"the body settled, under a degree short as the stock's does"
	);
	app.hold(compass(key), run, sprint);
	let mut from = START;
	let mut to = START;
	for tick in 0..(4.0 * TICK_RATE) as usize {
		// the mouse stays where it is on the screen, which the camera keeps centred on the player: the same direction from the player
		let at = app.place();
		aim_at(&mut app, Some(point_from(at, facing_degrees, 6.0)));
		app.tick();
		if tick + 1 == (2.0 * TICK_RATE) as usize {
			from = app.place();
		}
		to = app.place();
	}
	(to.0 - from.0).hypot(to.1 - from.1) / 2.0
}

/// The signed angle from `from` to `to` in degrees, the short way.
fn shortest_degrees(
	from: f64,
	to: f64,
) -> f64 {
	(to - from + 540.0).rem_euclid(360.0) - 180.0
}

fn within(
	got: f64,
	want: f64,
	percent: f64,
) -> bool {
	(got - want).abs() / want * 100.0 <= percent
}

/// PL-T1, PL-T5, PL-T6: the forward vector takes the aim direction in the update the aim begins, whatever angle it is.
#[test]
fn the_facing_is_the_aim_direction_at_once_and_not_rounded() {
	let mut app = app();
	for degrees in [0.0_f64, -26.565, 10.0, 91.0, 179.0, -170.0] {
		aim_at(&mut app, Some(point_toward(degrees, 4.0)));
		app.tick();
		assert!(
			(facing(&app).to_degrees() - degrees).abs() < 1e-9,
			"{degrees}: {}",
			facing(&app).to_degrees()
		);
	}
}

/// PL-T2: the body angle steps toward the aim at the standing turn rate (client-rates T1: 45 degrees in 0.183 s, 135 in 0.333 s, 180 in
/// 0.4 s; the body starts facing south-east, 45 degrees), never passes it, does not spin and ends on it.
#[test]
fn the_body_turns_to_the_aim_at_the_measured_rate_and_stops_on_it() {
	for (degrees, seconds) in [(0.0_f64, 0.183), (-90.0, 0.333), (-135.0, 0.4)] {
		let mut app = app();
		let target = degrees.to_radians();
		aim_at(&mut app, Some(point_toward(degrees, 4.0)));
		let mut last_left = shortest_turn(body_angle(&app), target).abs();
		let mut within_five = None;
		for tick in 1..=60 {
			app.tick();
			let left = shortest_turn(body_angle(&app), target).abs();
			assert!(left <= last_left + 1e-12, "{degrees}: turning away at tick {tick}");
			assert!(body_angle(&app).is_finite());
			if within_five.is_none() && left.to_degrees() < 5.0 {
				within_five = Some(f64::from(tick) / TICK_RATE);
			}
			last_left = left;
		}
		let took = within_five.expect("arrived");
		assert!((took - seconds).abs() < 0.08, "{degrees}: {took} s against {seconds} s");
		assert!(last_left.to_degrees() <= 1.0, "settled on the aim, under a degree short");
	}
}

/// PL-A1: the aim flag follows the input, and the facing the keys gave comes back when the aim ends (PL-T1).
#[test]
fn the_keys_face_the_move_again_when_the_aim_ends() {
	let mut app = app();
	app.hold(compass("E"), false, false);
	aim_at(&mut app, Some(point_toward(-135.0, 4.0)));
	app.tick();
	assert!(app.runner.world.get::<&Aiming>(app.player).expect("aiming").0);
	assert!((facing(&app).to_degrees() - SCREEN_UP).abs() < 1e-9, "the aim, not the keys");
	stop_aiming(&mut app);
	app.tick();
	assert!(!app.runner.world.get::<&Aiming>(app.player).expect("aiming").0);
	assert!(facing(&app).to_degrees().abs() < 1e-9, "east again, from the keys");
}

/// PL-A1: the run and sprint keys are off for the speed decision while aiming; the gait is a walk.
#[test]
fn an_aiming_player_walks_whatever_the_gait_keys() {
	let mut app = app();
	aim_at(&mut app, Some(point_toward(SCREEN_UP, 4.0)));
	app.hold(compass("NW"), true, true);
	for _ in 0..5 {
		app.tick();
	}
	assert_eq!(gait(&app), Some(Gait::Walk));
	stop_aiming(&mut app);
	app.tick();
	assert_eq!(gait(&app), Some(Gait::Sprint));
}

/// PL-A2, client-rates G5: at the screen-up facing, 0.9944 toward and away and 0.7458 across, within 1 percent.
#[test]
fn the_speeds_at_the_screen_up_facing_are_the_measured_ones() {
	for (key, wanted) in [("NW", 0.9944), ("SE", 0.9944), ("SW", 0.7458), ("NE", 0.7458)] {
		let got = strafe_speed(SCREEN_UP, key, false, false);
		assert!(within(got, wanted, 1.0), "{key}: {got:.4} against {wanted}");
	}
}

/// PL-A2, client-rates G5: at the screen-right facing, 0.9153 toward and away, 0.7457 and 0.7351 across, within 5 percent (the keys are 16.55,
/// 73.45 and 106.55 degrees off the facing, between rows of the table).
#[test]
fn the_speeds_at_the_screen_right_facing_are_the_measured_ones() {
	for (key, wanted) in [("NE", 0.9153), ("SW", 0.9153), ("SE", 0.7457), ("NW", 0.7351)] {
		let got = strafe_speed(SCREEN_RIGHT, key, false, false);
		assert!(within(got, wanted, 5.0), "{key}: {got:.4} against {wanted}");
	}
}

/// Client-rates G5: the run key (and the sprint key) change nothing.
#[test]
fn the_run_and_sprint_keys_change_nothing_while_aiming() {
	for key in ["NW", "SW"] {
		let walk = strafe_speed(SCREEN_UP, key, false, false);
		assert!((strafe_speed(SCREEN_UP, key, true, false) - walk).abs() < 1e-9, "run, {key}");
		assert!((strafe_speed(SCREEN_UP, key, true, true) - walk).abs() < 1e-9, "sprint, {key}");
	}
}

/// PL-A2, PL-A3: the variables the strafe clips read, while strafing and after.
#[test]
fn the_strafe_variables_are_published_for_the_animation() {
	let mut app = app();
	assert_eq!(strafe(&app), StrafeVariables::OFF);
	aim_at(&mut app, Some(point_toward(SCREEN_UP, 4.0)));
	for _ in 0..40 {
		app.tick();
	}
	let idle = strafe(&app);
	assert!(idle.strafing, "aiming is strafing (isStrafing)");
	assert!((idle.speed - 0.72).abs() < 1e-4, "{}", idle.speed);
	assert_eq!((idle.delta_x, idle.delta_y), (0.0, 0.0), "no keys, no move direction");
	app.hold(compass("NE"), false, false);
	app.tick();
	let across = strafe(&app);
	assert!((across.delta_x - 1.0).abs() < 1e-3 && across.delta_y.abs() < 0.02, "{across:?}");
	app.hold(compass("NW"), false, false);
	app.tick();
	let ahead = strafe(&app);
	assert!(ahead.delta_x.abs() < 0.02 && (ahead.delta_y - 1.0).abs() < 1e-3, "{ahead:?}");
	stop_aiming(&mut app);
	app.tick();
	let after = strafe(&app);
	assert!(!after.strafing && (after.delta_x, after.delta_y) == (0.0, 0.0), "{after:?}");
	assert!(
		(after.speed - 0.72).abs() < 1e-4,
		"the strafe variable keeps its last value (AIM-S2): {}",
		after.speed
	);
}

/// The mouse on the player gives no direction: the facing and the body stay, nothing is NaN.
#[test]
fn a_mouse_on_the_player_keeps_the_facing() {
	let mut app = app();
	aim_at(&mut app, Some(point_toward(-90.0, 4.0)));
	for _ in 0..30 {
		app.tick();
	}
	let kept = facing(&app);
	aim_at(&mut app, Some(START));
	for _ in 0..10 {
		app.tick();
	}
	assert_eq!(facing(&app), kept);
	aim_at(&mut app, None);
	app.tick();
	assert_eq!(facing(&app), kept, "no point, no change");
}

/// The state of a scripted aim, with the mouse circling the player and the keys changing: the places and angles as bits.
fn scripted_aim(configure: impl FnOnce(&mut Runner)) -> Vec<u64> {
	let mut app = app();
	configure(&mut app.runner);
	let keys = ["NW", "NE", "SE", "SW", "N", "E", "S", "W"];
	let mut state = Vec::new();
	for tick in 0..600_usize {
		let degrees = tick as f64 * 3.7;
		aim_at(&mut app, Some(point_toward(degrees, 3.0 + (tick % 7) as f64)));
		if tick % 45 == 0 {
			app.hold(compass(keys[(tick / 45) % keys.len()]), tick % 90 == 0, false);
		}
		app.tick();
		let at = app.place();
		for value in [at.0, at.1, facing(&app), body_angle(&app)] {
			assert!(value.is_finite(), "tick {tick}");
			state.push(value.to_bits());
		}
	}
	state
}

/// The same state on every executor, with and without fusion (the scheduler's determinism rule).
#[test]
fn every_executor_gives_the_same_aim() {
	let serial = scripted_aim(|_| {});
	let pool = scripted_aim(|runner| {
		runner.set_executor(Executor::Pool);
		runner.set_threads(4);
	});
	let unfused = scripted_aim(|runner| {
		runner.set_executor(Executor::Pool);
		runner.set_threads(4);
		runner.set_fusion(false);
	});
	let auto = scripted_aim(|runner| runner.set_executor(Executor::Auto));
	assert_eq!(serial, pool);
	assert_eq!(serial, unfused);
	assert_eq!(serial, auto);
}

/// A long scripted aim with the mouse circling: the body follows the aim without spinning (it never turns more than a turning clip's
/// 9 degrees an update) and the player never stalls while a key is held.
#[test]
fn a_circling_mouse_does_not_spin_the_body_or_stall_the_player() {
	let mut app = app();
	app.hold(compass("E"), false, false);
	let mut last_body = body_angle(&app);
	let mut last_place = app.place();
	let mut stalled = 0;
	for tick in 0..900_usize {
		aim_at(&mut app, Some(point_toward(tick as f64 * 1.5, 5.0)));
		app.tick();
		let turned = shortest_turn(last_body, body_angle(&app)).to_degrees().abs();
		assert!(turned <= 9.01, "tick {tick}: turned {turned} degrees");
		last_body = body_angle(&app);
		let place = app.place();
		if tick > 30 && (place.0 - last_place.0).hypot(place.1 - last_place.1) < 1e-9 {
			stalled += 1;
		}
		last_place = place;
	}
	assert_eq!(stalled, 0, "the player moved every update");
}

/// The distance the player moves in one update, in tiles a second, for each of `ticks` updates.
fn steps_per_second(
	app: &mut PlayerApp,
	ticks: usize,
) -> Vec<f64> {
	let mut place = app.place();
	(0..ticks)
		.map(|_| {
			app.tick();
			let now = app.place();
			let step = (now.0 - place.0).hypot(now.1 - place.1) * TICK_RATE;
			place = now;
			step
		})
		.collect()
}

/// AIM-S8: toward the facing the player is at speed ten updates after the keys go down (nothing for the first three, then 0.083, 0.083, 0.166,
/// 0.249, 0.331, 0.829, 0.911 and 0.994 of the steady speed in the stock's steps), and stops eight updates after the three that the speed holds.
#[test]
fn an_aiming_player_without_clips_starts_in_ten_updates_and_stops_in_eleven() {
	let mut app = app();
	aim_at(&mut app, Some(point_toward(SCREEN_UP, 6.0)));
	for _ in 0..60 {
		app.tick();
	}
	app.hold(compass("NW"), false, false);
	let start = steps_per_second(&mut app, 12);
	let steady = start[11];
	assert!(within(steady, 0.9944, 1.0), "{steady}");
	assert!(start[..3].iter().all(|speed| *speed < 1e-6), "{start:?}");
	assert!(start[3] > 0.05 * steady && start[7] < 0.4 * steady, "{start:?}");
	assert!(start[8] > 0.8 * steady && start[10] > 0.999 * steady, "{start:?}");
	app.hold(pz_player::logic::keys::MoveKeys::default(), false, false);
	let stop = steps_per_second(&mut app, 12);
	assert!(stop[..3].iter().all(|speed| within(*speed, steady, 0.1)), "{stop:?}");
	assert!(within(stop[3], 0.9115, 1.0) && within(stop[7], 0.3314, 1.0), "{stop:?}");
	assert!(stop[11] < 1e-6, "{stop:?}");
}

/// AIM-S8: the aim stance does not use the walk's 20-update curve; a walking player that begins to aim keeps moving.
#[test]
fn a_walking_player_that_begins_to_aim_keeps_moving() {
	let mut app = app();
	app.hold(compass("NW"), false, false);
	for _ in 0..90 {
		app.tick();
	}
	aim_at(&mut app, Some(point_toward(SCREEN_UP, 6.0)));
	let speeds = steps_per_second(&mut app, 3);
	assert!(speeds.iter().all(|speed| *speed > 0.9), "{speeds:?}");
}
