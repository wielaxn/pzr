//! The interact key through the scheduler over a hand-built world (spec player-interaction PI1 to PI5, world-interaction WI1): a tap and a hold at a
//! door, and the event of a key that finds nothing, counted by the requests the player makes of the host.

mod support;

use std::f64::consts::FRAC_PI_2;

use pz_player::{ContextRequest, ContextRequests, PlayerKeys};
use pz_world::fake::FlatObject;
use pz_world::ObjectKind;
use pz_world::SquarePos;
use support::{floor_with, PlayerApp};

const NORTH: f64 = -FRAC_PI_2;
/// The door stands on the north edge of the square (5, 5); the room is the square north of it.
const DOOR_SQUARE: (i32, i32) = (5, 5);

fn app_at(place: (f64, f64)) -> PlayerApp {
	let world = floor_with(&[(DOOR_SQUARE, FlatObject::of_kind("door_n_0", ObjectKind::Door))]);
	let mut app = PlayerApp::new(world, place);
	app.teleport(place, NORTH);
	app
}

/// Holds the interact key for `updates` updates, then lets go and runs three more. Returns every request, with the update it was made in.
fn press(
	app: &mut PlayerApp,
	updates: u32,
) -> Vec<(u32, ContextRequest)> {
	let mut made = Vec::new();
	for update in 1..=updates + 3 {
		app.runner.resources.write::<PlayerKeys>().expect("the keys").interact = update <= updates;
		app.tick();
		let mut requests = app.runner.resources.write::<ContextRequests>().expect("the requests");
		made.extend(requests.0.drain(..).map(|request| (update, request)));
	}
	made
}

fn toggles(requests: &[(u32, ContextRequest)]) -> usize {
	requests
		.iter()
		.filter(|(_, request)| matches!(request, ContextRequest::ToggleDoor { .. }))
		.count()
}

fn events(requests: &[(u32, ContextRequest)]) -> usize {
	requests
		.iter()
		.filter(|(_, request)| matches!(request, ContextRequest::ContextKey { .. }))
		.count()
}

// spec: WI1: a press released after 29 updates is a tap and toggles the door once.
#[test]
fn a_tap_at_a_door_asks_for_one_toggle_of_that_door() {
	let mut app = app_at((5.5, 5.5));
	let made = press(&mut app, 29);
	assert_eq!(toggles(&made), 1);
	assert_eq!(events(&made), 0);
	assert!(matches!(
		made[0].1,
		ContextRequest::ToggleDoor { square, index: 1, .. } if square == SquarePos::new(5, 5, 0)
	));
	assert_eq!(made[0].0, 30, "the decision is at the release");
}

// spec: WI1: 31 and 45 updates toggle twice: the hold at the half second and the release of the timer that started again.
#[test]
fn a_press_held_past_the_half_second_asks_for_two_toggles() {
	for updates in [31, 45] {
		let mut app = app_at((5.5, 5.5));
		let made = press(&mut app, updates);
		assert_eq!(toggles(&made), 2, "{updates} updates");
		assert_eq!(made[0].0, 30);
	}
}

// spec: WI1: the door is found from the room side too.
#[test]
fn the_door_is_found_from_the_other_side_of_its_edge() {
	let mut app = PlayerApp::new(
		floor_with(&[(DOOR_SQUARE, FlatObject::of_kind("door_n_0", ObjectKind::Door))]),
		(5.5, 4.5),
	);
	app.teleport((5.5, 4.5), FRAC_PI_2);
	assert_eq!(toggles(&press(&mut app, 3)), 1);
}

// spec: WI1: a fridge: one event for a 3-update press, 16 to 19 for 45 updates.
#[test]
fn a_key_that_finds_nothing_fires_one_event_for_a_tap_and_one_each_update_from_the_half_second() {
	let mut app = app_at((20.5, 20.5));
	let tap = press(&mut app, 3);
	assert_eq!((toggles(&tap), events(&tap)), (0, 1));
	let held = press(&mut app, 45);
	assert!((16..=19).contains(&events(&held)), "{}", events(&held));
}

// spec: WI1: the held time in the event is in milliseconds.
#[test]
fn the_event_carries_the_held_time_in_milliseconds() {
	let mut app = app_at((20.5, 20.5));
	let made = press(&mut app, 3);
	let ContextRequest::ContextKey {
		milliseconds,
		..
	} = made[0].1
	else {
		panic!("an event");
	};
	assert!((50..=70).contains(&milliseconds), "{milliseconds}");
}

// spec: PI1: a facing away from the door finds it behind the player; the door a step to the side is not found.
#[test]
fn a_door_beside_the_player_is_not_found() {
	let mut app = PlayerApp::new(
		floor_with(&[(DOOR_SQUARE, FlatObject::of_kind("door_n_0", ObjectKind::Door))]),
		(6.5, 5.5),
	);
	app.teleport((6.5, 5.5), NORTH);
	let made = press(&mut app, 3);
	assert_eq!((toggles(&made), events(&made)), (0, 1));
}
