//! One world for a game: the terrain the simulation changes and the handle another thread reads are the same world, and a thread that only
//! asks for chunks the world has is never held up by a reader.

use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use pz_entities::hecs::World as Entities;
use pz_world::edit::{WorldCommands, WorldEdit};
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};
use pz_world::{
	ObjectKind, ObjectState, SharedTerrain, SquareArea, SquarePos, StateChange, Terrain,
};

const DOOR_SQUARE: (i32, i32, i32) = (2, 2, 0);
const DOOR: usize = 1;
const LONG_ENOUGH: Duration = Duration::from_secs(5);

fn world_with_a_door() -> FlatWorld {
	let tiles = flat_catalog(&[
		("floor", &["solidfloor"], &[]),
		("door_shut", &["collideN", "doorN"], &[]),
	]);
	FlatWorld::new(tiles).with_square(
		DOOR_SQUARE,
		&[FlatObject::plain("floor"), FlatObject::of_kind("door_shut", ObjectKind::Door)],
	)
}

fn door_is_open(shared: &SharedTerrain) -> bool {
	let reader = shared.reader();
	let world = reader.read().expect("the lock");
	let square = world.square(SquarePos::from(DOOR_SQUARE)).expect("the door's square");
	match world.object_state(square.object(DOOR).expect("the door")) {
		ObjectState::Door(door) => door.open,
		other => panic!("not a door: {other:?}"),
	}
}

#[test]
fn a_door_the_simulation_opens_is_open_for_the_reader_of_the_same_world() {
	let shared = SharedTerrain::new(world_with_a_door());
	let mut terrain = Terrain::sharing(shared.clone());
	let revision = shared.read().revision();
	assert!(!door_is_open(&shared));
	let mut commands = WorldCommands::new();
	commands.record(WorldEdit::ChangeObject {
		pos: SquarePos::from(DOOR_SQUARE),
		index: DOOR,
		change: StateChange::Open {
			keys: vec![],
		},
	});
	terrain.apply(&mut commands, &mut Entities::new());
	assert!(door_is_open(&shared), "the reader sees the change at once: there is no second copy");
	assert!(shared.read().revision() > revision, "the edit raises the revision the window watches");
}

#[test]
fn a_handle_made_from_the_terrain_is_the_terrains_own_world() {
	let terrain = Terrain::new(world_with_a_door());
	let shared = terrain.shared();
	let mut other = Terrain::sharing(shared.clone());
	let mut commands = WorldCommands::new();
	commands.record(WorldEdit::ChangeObject {
		pos: SquarePos::from(DOOR_SQUARE),
		index: DOOR,
		change: StateChange::Open {
			keys: vec![],
		},
	});
	other.apply(&mut commands, &mut Entities::new());
	let view = terrain.view();
	let square = view.square(SquarePos::from(DOOR_SQUARE)).expect("square");
	assert!(matches!(
		view.object_state(square.object(DOOR).expect("door")),
		ObjectState::Door(door) if door.open
	));
}

#[test]
fn asking_for_chunks_the_world_has_takes_no_exclusive_hold() {
	let shared = SharedTerrain::new(world_with_a_door());
	let area = SquareArea::new((0, 0), (8, 8));
	let (done, answered) = channel();
	let reading = shared.read();
	let asker = {
		let shared = shared.clone();
		thread::spawn(move || {
			shared.ensure_area(area);
			let _ = done.send(());
		})
	};
	let in_time = answered.recv_timeout(LONG_ENOUGH).is_ok();
	drop(reading);
	asker.join().expect("the asking thread ends");
	assert!(in_time, "ensure_area waited for the reader although every chunk of the area is loaded");
}
