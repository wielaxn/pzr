//! The player's walk along a route (spec player-locomotion PL-P1 to PL-P6): the Lua's `pathToLocation` gives the player a goal, the path service answers
//! three updates later, the player walks the route as if the keys gave the direction, stops near its end, creeps to the exact point and the walk is
//! reported over a while after that; a goal with no route fails in three updates, a walk that cannot move fails by itself.

mod support;

use pz_actors::placement::Position;
use pz_actors::{PathGoal, PathProgress};
use pz_world::fake::FlatObject;
use support::{PlayerApp, floor_with, west_wall};

const START: (f64, f64) = (30.5, 30.5);

fn walker() -> PlayerApp {
	PlayerApp::walking(floor_with(&[]), START)
}

fn walk_to(
	app: &mut PlayerApp,
	x: f64,
	y: f64,
) {
	let player = app.player;
	app.runner.world.insert_one(player, PathGoal::to_location(x, y, 0)).expect("the goal is set");
}

fn progress(app: &PlayerApp) -> PathProgress {
	app.runner.world.get::<&PathGoal>(app.player).expect("a goal").progress
}

fn ticks_until_over(
	app: &mut PlayerApp,
	limit: u32,
) -> Option<u32> {
	for tick in 1..=limit {
		app.tick();
		if progress(app) != PathProgress::Working {
			return Some(tick);
		}
	}
	None
}

#[test]
fn a_walk_east_ends_on_the_centre_of_the_square_and_is_reported_over_after_the_stop() {
	let mut app = walker();
	walk_to(&mut app, 36.0, 30.0, );
	let over = ticks_until_over(&mut app, 600).expect("the walk ends");
	let (x, y) = app.place();
	assert!((x - 36.5).abs() < 1e-9 && (y - 30.5).abs() < 1e-9, "stopped at {x},{y}");
	assert_eq!(progress(&app), PathProgress::Succeeded);
	assert!(over > 100, "six squares take longer than {over} updates");
}

#[test]
fn nothing_moves_until_the_route_is_back_three_updates_after_the_ask() {
	let mut app = walker();
	walk_to(&mut app, 36.0, 30.0);
	for _ in 0..3 {
		app.tick();
		assert_eq!(app.place(), START, "the route is not back yet");
	}
	app.tick();
	app.tick();
	app.tick();
	assert!(app.place().0 > START.0, "the player has taken a step");
}

#[test]
fn a_walk_to_the_square_the_player_stands_on_succeeds_without_moving() {
	let mut app = walker();
	walk_to(&mut app, 30.0, 30.0);
	let over = ticks_until_over(&mut app, 20).expect("the walk ends");
	assert_eq!(app.place(), START);
	assert_eq!(progress(&app), PathProgress::Succeeded);
	assert!(over <= 3, "over after {over}");
}

#[test]
fn a_goal_inside_a_solid_square_fails_in_three_updates_and_the_player_stays() {
	let mut app = PlayerApp::walking(floor_with(&[((36, 30), FlatObject::plain("crate_0"))]), START);
	walk_to(&mut app, 36.0, 30.0);
	let over = ticks_until_over(&mut app, 20).expect("the walk ends");
	assert_eq!(progress(&app), PathProgress::Failed);
	assert_eq!(app.place(), START);
	assert!(over <= 4, "failed after {over}");
}

#[test]
fn a_route_round_a_wall_is_walked_to_its_end() {
	let mut app = PlayerApp::walking(floor_with(&west_wall(33, 26, 34)), START);
	walk_to(&mut app, 36.0, 30.0);
	ticks_until_over(&mut app, 1500).expect("the walk ends");
	let (x, y) = app.place();
	assert!((x - 36.5).abs() < 1e-9 && (y - 30.5).abs() < 1e-9, "stopped at {x},{y}");
}

#[test]
fn a_walk_that_cannot_move_the_player_fails_by_itself() {
	// a wall on the west face of the square east of the start, longer than the world: the path finder sees no way round it that the player can walk
	let mut app = PlayerApp::walking(floor_with(&west_wall(31, 0, 59)), START);
	walk_to(&mut app, 36.0, 30.0);
	let over = ticks_until_over(&mut app, 400);
	assert_eq!(progress(&app), PathProgress::Failed, "ended after {over:?}");
}

#[test]
fn a_cancelled_walk_steers_nothing() {
	let mut app = walker();
	walk_to(&mut app, 36.0, 30.0);
	for _ in 0..40 {
		app.tick();
	}
	let player = app.player;
	app.runner.world.get::<&mut PathGoal>(player).expect("a goal").cancelled = true;
	app.tick();
	let at = app.place();
	for _ in 0..60 {
		app.tick();
	}
	let (x, _) = app.place();
	assert!(x - at.0 < 0.6, "the player coasted on to {x}");
	let position = *app.runner.world.get::<&Position>(player).expect("a position");
	assert!(position.x < 36.5);
}

/// PL-P5: a closed door on the route is handed to the host to toggle, once, as the player comes within half a square of its plane.
#[test]
fn a_closed_door_on_the_route_is_asked_to_be_opened_once_when_the_player_is_near_it() {
	use pz_player::{ContextRequest, ContextRequests};
	use pz_world::ObjectKind;
	// a door on the north edge of the square (30, 28), straight on the way north
	let door = FlatObject::of_kind("door_n_0", ObjectKind::Door);
	let mut app = PlayerApp::walking(floor_with(&[((30, 28), door)]), START);
	walk_to(&mut app, 30.0, 26.0);
	let mut asked = Vec::new();
	let mut nearest_when_asked = None;
	for _ in 0..400 {
		app.tick();
		let requests = std::mem::take(&mut app.runner.resources.write::<ContextRequests>().expect("the requests").0);
		for request in requests {
			if let ContextRequest::ToggleDoor { square, .. } = request {
				asked.push((square.x, square.y));
				nearest_when_asked.get_or_insert(app.place());
			}
		}
	}
	assert_eq!(asked, vec![(30, 28)], "one request, for the door's square");
	let (_, y) = nearest_when_asked.expect("a request");
	assert!(y > 28.0 && y < 28.6, "asked at y {y}: within half a square of the plane at 28.0");
}
