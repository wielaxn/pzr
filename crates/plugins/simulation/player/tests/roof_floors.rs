//! A player standing at a roof level over a room adds the roof floors above it, once (spec `spec/render/cutaway.md` C31), through the
//! scheduler: the system of the World stage records the edits and the world applies them.

mod support;

use pz_actors::placement::Position;
use pz_world::fake::{FlatObject, flat_catalog_with_types};
use pz_world::{FlatWorld, RoomId, SquarePos, Terrain};

use support::PlayerApp;

/// The room: 3 by 2 squares at level 0, x 10 to 12 and y 10 to 11.
const ROOM_SQUARES: i32 = 6;

fn world() -> FlatWorld {
	let tiles = flat_catalog_with_types(&[
		("floor_0", None, &["solidfloor"], &[]),
		("slope_0", Some("WestRoofT"), &[], &[]),
		("carpentry_02_57", None, &["solidfloor"], &[]),
	]);
	let mut world = FlatWorld::new(tiles).with_rooms(&[("kitchen", 0, vec![[10, 10, 3, 2]])]);
	for y in 10..12 {
		for x in 10..13 {
			world = world.with_square((x, y, 0), &[FlatObject::plain("floor_0")]);
			world = world.with_square((x, y, 1), &[FlatObject::plain("slope_0")]);
		}
	}
	world
}

fn app_at_level(level: i32) -> PlayerApp {
	let app = PlayerApp::new(world(), (11.5, 10.5));
	app.runner.world.get::<&mut Position>(app.player).expect("a position").level = level;
	app
}

fn objects_at(
	app: &PlayerApp,
	at: (i32, i32, i32),
) -> usize {
	let terrain = app.runner.resources.read::<Terrain>().expect("the terrain");
	terrain
		.view()
		.square(SquarePos::new(at.0, at.1, at.2))
		.map_or(0, |square| square.object_count())
}

fn floors_added(app: &PlayerApp) -> usize {
	(10..12)
		.flat_map(|y| (10..13).map(move |x| (x, y)))
		.filter(|&(x, y)| objects_at(app, (x, y, 1)) == 2)
		.count()
}

#[test]
fn a_player_at_the_roof_level_floors_the_room_below_once() {
	let mut app = app_at_level(1);
	for _ in 0..4 {
		app.tick();
	}
	assert_eq!(floors_added(&app), ROOM_SQUARES as usize);
	let terrain = app.runner.resources.read::<Terrain>().expect("the terrain");
	let room = terrain.view().room_at(SquarePos::new(11, 10, 0)).expect("the room").id;
	assert!(terrain.view().is_roof_fixed(RoomId(room)));
	drop(terrain);
	for _ in 0..4 {
		app.tick();
	}
	assert_eq!(floors_added(&app), ROOM_SQUARES as usize, "a fixed room adds nothing more");
}

#[test]
fn a_player_on_the_ground_adds_nothing() {
	let mut app = app_at_level(0);
	for _ in 0..4 {
		app.tick();
	}
	assert_eq!(floors_added(&app), 0);
}
