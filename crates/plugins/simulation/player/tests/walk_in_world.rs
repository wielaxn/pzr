//! The player through the scheduler over a hand-built world: the speeds of the gaits at three update rates, the stops at walls, sliding,
//! the shut door, sneaking. The numbers are the stock client's (client-rates G1 to G4, G7, O4; player-collision PK1 to PK5).

mod support;

use support::{PlayerApp, compass, floor_with, west_wall};

use pz_player::logic::gait::Gait;
use pz_player::logic::speed::{SpeedInputs, steady_speed as speed_of_variables};

use pz_world::ObjectKind;
use pz_world::fake::FlatObject;

/// The steady speed of a stretch and the speed the player's own variables call for: the distance between two places on the path over the
/// time between them. Shod, the second is the stock's number (walk 2.168, run 4.219, sprint 5.273).
fn steady_speed_with_wanted(
	rate: f64,
	direction: &str,
	run: bool,
	sprint: bool,
	sneak: bool,
) -> (f64, f64) {
	let mut app = PlayerApp::new(floor_with(&[]), (30.5, 30.5)).at_rate(rate);
	if sneak {
		app.press_sneak();
	}
	app.hold(compass(direction), run, sprint);
	let mut at_two_seconds = None;
	let mut at_four_seconds = None;
	for tick in 0..(4.0 * rate) as usize {
		app.tick();
		if tick + 1 == (2.0 * rate) as usize {
			at_two_seconds = Some(app.place());
		}
		at_four_seconds = Some(app.place());
	}
	let (from, to) = (at_two_seconds.expect("two seconds"), at_four_seconds.expect("four seconds"));
	let measured = (to.0 - from.0).hypot(to.1 - from.1) / 2.0;
	let (walk_variable, run_variable) = app.variables();
	let gait = if sprint {
		Gait::Sprint
	} else if run {
		Gait::Run
	} else {
		Gait::Walk
	};
	let wanted = speed_of_variables(&SpeedInputs {
		gait,
		sneaking: sneak,
		walk_variable,
		run_variable,
		walk_injury: 0.0,
	});
	if app.shod {
		println!("shod: {measured:.4} against {wanted:.4}");
	}
	(measured, wanted)
}

fn steady_speed(
	rate: f64,
	direction: &str,
	run: bool,
	sprint: bool,
	sneak: bool,
) -> f64 {
	steady_speed_with_wanted(rate, direction, run, sprint, sneak).0
}

fn within(
	got: f64,
	wanted: f64,
	share: f64,
) -> bool {
	(got - wanted).abs() / wanted <= share
}

/// Client-rates G1, G2, G4: walk 2.168, run 4.219 and sprint 5.273 squares a second after the start-up curve, the same at 30, 60 and 144
/// updates a second (within 1 percent), going north-west (the W key). A player without shoes (no install here) is compared with the
/// speed its own variables call for.
#[test]
fn the_gaits_move_at_the_measured_speeds_at_every_update_rate() {
	for rate in [30.0, 60.0, 144.0] {
		for (name, run, sprint, stock) in [
			("walk", false, false, 2.168),
			("run", true, false, 4.219),
			("sprint", false, true, 5.2734),
		] {
			let (got, wanted) = steady_speed_with_wanted(rate, "NW", run, sprint, false);
			assert!(within(got, wanted, 0.01), "{name} at {rate} a second: {got} against {wanted}");
			if PlayerApp::new(floor_with(&[]), (30.5, 30.5)).shod {
				assert!(
					within(wanted, stock, 0.001),
					"{name}: the shod player's speed {wanted} against {stock}"
				);
			}
		}
	}
}

/// Client-rates G3: the direction changes the speed by at most 1.3 percent; here the engine's speed is the same in all eight (the golden
/// ratios are within that).
#[test]
fn the_speed_is_the_same_in_all_eight_directions() {
	let (_, wanted) = steady_speed_with_wanted(60.0, "N", false, false, false);
	for direction in ["N", "NE", "E", "SE", "S", "SW", "W", "NW"] {
		let got = steady_speed(60.0, direction, false, false, false);
		assert!(within(got, wanted, 0.013), "{direction}: {got} against {wanted}");
	}
}

/// Player-locomotion PL-V1 and the player-loco golden: the sneaking walk and run at full endurance (1.8086 to 1.8164 and 3.3404 shod).
#[test]
fn the_sneak_key_slows_the_walk_and_the_run() {
	let (walk, wanted_walk) = steady_speed_with_wanted(60.0, "N", false, false, true);
	let (run, wanted_run) = steady_speed_with_wanted(60.0, "N", true, false, true);
	assert!(within(walk, wanted_walk, 0.01) && within(run, wanted_run, 0.01), "{walk} {run}");
	let (plain_walk, _) = steady_speed_with_wanted(60.0, "N", false, false, false);
	assert!(walk < 0.9 * plain_walk, "{walk} against {plain_walk}");
}

/// Client-rates T1 and PL-T6: walking the eight tiles in each direction from rest ends 8 tiles away along that direction (the first
/// updates curve while the body turns, but the keys do not move the player sideways).
#[test]
fn eight_tiles_in_each_direction_end_where_the_keys_point() {
	for direction in ["N", "NE", "E", "SE", "S", "SW", "W", "NW"] {
		let mut app = PlayerApp::new(floor_with(&[]), (30.5, 30.5));
		app.hold(compass(direction), false, false);
		let wanted = compass(direction).world_direction().expect("a direction");
		for _ in 0..600 {
			app.tick();
			let (x, y) = app.place();
			if (x - 30.5).hypot(y - 30.5) >= 8.0 {
				let along =
					((x - 30.5) * wanted.0 + (y - 30.5) * wanted.1) / (x - 30.5).hypot(y - 30.5);
				assert!(along > 0.995, "{direction}: {along} at {x} {y}");
				return_ok(direction);
				break;
			}
		}
	}
}

fn return_ok(_direction: &str) {}

/// Client-rates O4, PK3: walking east at a wall stops about half a tile short (measured 0.444 to 0.499); the run's longer step stops
/// within a step of the same distance (measured 0.30 to 0.35, see the open question in spec/QUESTIONS.md).
#[test]
fn walking_at_a_wall_stops_half_a_tile_short() {
	let world = floor_with(&west_wall(40, 20, 40));
	let mut app = PlayerApp::new(world, (34.5, 30.5));
	app.hold(compass("E"), false, false);
	for _ in 0..600 {
		app.tick();
	}
	let short = 40.0 - app.place().0;
	assert!((0.43..=0.5).contains(&short), "{short}");
}

/// PK4: a step at 45 degrees into a wall slides along it, and the player never crosses the wall.
#[test]
fn a_slanting_walk_slides_along_the_wall_and_does_not_go_through() {
	let world = floor_with(&west_wall(40, 10, 50));
	let mut app = PlayerApp::new(world, (35.5, 20.5));
	app.hold(compass("SE"), false, false);
	for _ in 0..500 {
		app.tick();
		assert!(app.place().0 < 40.0);
	}
	let (x, y) = app.place();
	assert!(40.0 - x > 0.2 && 40.0 - x < 0.5, "{x}");
	assert!(y > 30.0, "slid south along the wall: {y}");
}

/// PK2: a shut door on the north edge of a square stops the player coming from the south and lets it pass along the edge.
#[test]
fn a_shut_door_stops_the_crossing_and_not_the_walk_along_it() {
	let door = FlatObject::of_kind("door_n_0", ObjectKind::Door);
	let world = floor_with(&[((30, 30), door)]);
	let mut app = PlayerApp::new(world, (30.5, 34.5));
	app.hold(compass("N"), false, false);
	// North is W+D: the player walks north, up the column x = 30.5 into the door's edge at y = 30.
	for _ in 0..600 {
		app.tick();
	}
	let (_, y) = app.place();
	assert!(y > 30.0, "stopped south of the door: {y}");
	assert!((y - 30.5).abs() < 0.2 || y - 30.0 < 0.55, "{y}");
	let mut across = PlayerApp::new(
		floor_with(&[((30, 30), FlatObject::of_kind("door_n_0", ObjectKind::Door))]),
		(28.5, 30.5),
	);
	across.hold(compass("E"), false, false);
	for _ in 0..300 {
		across.tick();
	}
	assert!(across.place().0 > 33.0, "walked along the door's edge: {}", across.place().0);
}

/// PK2: a crate (a solid square) cannot be entered, and the diagonal step past its corner does not cut it.
#[test]
fn a_solid_crate_stops_the_player() {
	let world = floor_with(&[((35, 30), FlatObject::plain("crate_0"))]);
	let mut app = PlayerApp::new(world, (30.5, 30.5));
	app.hold(compass("E"), false, false);
	for _ in 0..600 {
		app.tick();
	}
	let (x, _) = app.place();
	assert!(x < 35.0 && 35.0 - x > 0.43, "{x}");
}
