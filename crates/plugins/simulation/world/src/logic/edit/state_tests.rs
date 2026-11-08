//! Tests of the edits that change an object's state: what readers see, the revisions that make caches follow, and the refusals.

use crate::ecs::components::entity_state_of;
use crate::types::Entities;

use super::*;
use crate::fake::{FlatObject, FlatWorld, flat_catalog};
use crate::object_state::{
	Barricade, ChangeRefused, DoorLock, DoorState, StateChange, WindowState,
};
use crate::objects::ObjectKind;
use crate::view::{ObjectState, SquarePos, WorldView};

const TILES: [(&str, &[&str], &[&str]); 7] = [
	("floor", &["solidfloor"], &[]),
	("door_shut", &["collideN", "doorN"], &[]),
	("door_open", &["doorN", "open"], &[]),
	("garage_door", &["collideN", "doorN"], &["GarageDoor"]),
	("window_n", &["WindowN"], &["WindowN"]),
	("curtain", &["attachedN"], &[]),
	("lamp", &[], &[]),
];
const DOOR_SQUARE: (i32, i32, i32) = (2, 2, 0);
/// A square in another chunk, to see that its revision stays.
const FAR_SQUARE: (i32, i32, i32) = (30, 2, 0);
const KEY: i32 = 5150;

fn world() -> FlatWorld {
	FlatWorld::new(flat_catalog(&TILES))
		.with_square(
			DOOR_SQUARE,
			&[
				FlatObject::plain("floor"),
				FlatObject::of_kind("door_shut", ObjectKind::Door),
				FlatObject::of_kind("window_n", ObjectKind::Window),
				FlatObject::of_kind("curtain", ObjectKind::Curtain),
				FlatObject::of_kind("garage_door", ObjectKind::Door),
				FlatObject::of_kind("door_open", ObjectKind::Door),
				FlatObject::of_kind("lamp", ObjectKind::LightSwitch),
			],
		)
		.with_square(FAR_SQUARE, &[FlatObject::plain("floor")])
}

const DOOR: usize = 1;
const WINDOW: usize = 2;
const CURTAIN: usize = 3;
const GARAGE: usize = 4;
const OPEN_DOOR: usize = 5;
const SWITCH: usize = 6;

fn here() -> SquarePos {
	SquarePos::from(DOOR_SQUARE)
}

fn state(
	world: &FlatWorld,
	index: usize,
) -> ObjectState {
	let object = world.square(here()).and_then(|square| square.object(index)).expect("the object");
	world.object_state(object)
}

fn door_of(
	world: &FlatWorld,
	index: usize,
) -> DoorState {
	match state(world, index) {
		ObjectState::Door(door) => door,
		other => panic!("not a door: {other:?}"),
	}
}

fn chunk_revision(
	world: &FlatWorld,
	pos: SquarePos,
) -> u32 {
	world.chunk(pos.chunk()).expect("loaded").revision()
}

fn change(
	world: &mut FlatWorld,
	entities: &mut Entities,
	index: usize,
	change: StateChange,
) -> Result<(), WorldEditError> {
	world.editor(entities).apply(&WorldEdit::ChangeObject {
		pos: here(),
		index,
		change,
	})
}

fn open_with(keys: &[i32]) -> StateChange {
	StateChange::Open {
		keys: keys.to_vec(),
	}
}

#[test]
fn an_untouched_object_reads_the_state_of_its_picture_and_has_no_entity() {
	let world = world();
	assert!(!door_of(&world, DOOR).open);
	assert!(door_of(&world, OPEN_DOOR).open, "the picture is the open one");
	assert_eq!(
		state(&world, CURTAIN),
		ObjectState::Curtain {
			open: true
		}
	);
	assert_eq!(state(&world, WINDOW), ObjectState::Window(WindowState::default()));
	assert_eq!(
		state(&world, SWITCH),
		ObjectState::LightSwitch {
			on: false
		}
	);
	assert!(world.square(here()).and_then(|s| s.object(DOOR)).and_then(|o| o.entity()).is_none());
}

#[test]
fn opening_a_door_shows_to_every_reader_with_the_chunk_revision_and_the_log() {
	let (mut world, mut entities) = (world(), Entities::new());
	let (before_chunk, before_far) =
		(chunk_revision(&world, here()), chunk_revision(&world, SquarePos::from(FAR_SQUARE)));
	let before_world = world.revision();
	change(&mut world, &mut entities, DOOR, open_with(&[])).expect("opens");
	assert!(door_of(&world, DOOR).open);
	assert!(chunk_revision(&world, here()) > before_chunk, "a cache of the chunk is made again");
	assert_eq!(chunk_revision(&world, SquarePos::from(FAR_SQUARE)), before_far);
	assert!(world.revision() > before_world);
	let object = world.square(here()).and_then(|s| s.object(DOOR)).expect("object");
	assert_eq!(entity_state_of(&entities, object), Some(world.object_state(object)));
	let log = world.take_changes();
	assert!(log.iter().any(|c| c.kind == ChangeKind::StateChanged && c.pos == here()));
	change(&mut world, &mut entities, DOOR, StateChange::Close).expect("shuts");
	assert!(!door_of(&world, DOOR).open);
	change(&mut world, &mut entities, OPEN_DOOR, StateChange::Close)
		.expect("shuts a door that was drawn open");
	assert!(!door_of(&world, OPEN_DOOR).open);
}

// spec: doors-windows D4.
#[test]
fn a_locked_door_refuses_without_its_key_and_changes_nothing() {
	let (mut world, mut entities) = (world(), Entities::new());
	let locked = ObjectState::Door(DoorState {
		lock: DoorLock::LockedByKey,
		key_number: KEY,
		..DoorState::default()
	});
	world.editor(&mut entities).set_object_state(here(), DOOR, locked).expect("set");
	let (revision, entity_count) = (chunk_revision(&world, here()), entities.len());
	world.take_changes();
	let refused = change(&mut world, &mut entities, DOOR, open_with(&[KEY + 1]));
	assert_eq!(
		refused,
		Err(WorldEditError::StateRefused {
			pos: here(),
			index: DOOR,
			reason: ChangeRefused::Locked
		})
	);
	assert_eq!(state(&world, DOOR), locked);
	assert_eq!(chunk_revision(&world, here()), revision);
	assert_eq!(entities.len(), entity_count);
	assert!(world.take_changes().is_empty());
	change(&mut world, &mut entities, DOOR, open_with(&[1, KEY])).expect("the key fits");
	assert_eq!(
		door_of(&world, DOOR),
		DoorState {
			open: true,
			lock: DoorLock::Unlocked,
			key_number: KEY,
			barricade: None
		}
	);
}

#[test]
fn a_refused_change_on_an_untouched_object_does_not_promote_it() {
	let (mut world, mut entities) = (world(), Entities::new());
	let refused = change(&mut world, &mut entities, CURTAIN, StateChange::Lock);
	assert!(refused.is_err());
	assert!(entities.is_empty());
	assert!(world.take_changes().is_empty());
}

// spec: doors-windows B1, B3, D2.
#[test]
fn planks_follow_the_barricade_rules_and_a_change_that_changes_nothing_is_not_an_edit() {
	let (mut world, mut entities) = (world(), Entities::new());
	for _ in 0..4 {
		change(
			&mut world,
			&mut entities,
			DOOR,
			StateChange::AddPlank {
				health: 1000,
			},
		)
		.expect("plank");
	}
	let planks = |world: &FlatWorld, index| world_barricade(world, index).map(|b| b.planks());
	assert_eq!(planks(&world, DOOR), Some(4));
	let revision = chunk_revision(&world, here());
	change(
		&mut world,
		&mut entities,
		DOOR,
		StateChange::AddPlank {
			health: 1000,
		},
	)
	.expect("the fifth is ignored");
	change(
		&mut world,
		&mut entities,
		DOOR,
		StateChange::AddMetalSheet {
			health: 5000,
		},
	)
	.expect("a sheet after planks is ignored");
	assert_eq!(chunk_revision(&world, here()), revision);
	assert_eq!(
		change(
			&mut world,
			&mut entities,
			GARAGE,
			StateChange::AddPlank {
				health: 1000
			}
		),
		Err(WorldEditError::StateRefused {
			pos: here(),
			index: GARAGE,
			reason: ChangeRefused::BarricadeNotAllowed
		})
	);
	for _ in 0..4 {
		change(&mut world, &mut entities, DOOR, StateChange::RemovePlank).expect("plank off");
	}
	assert_eq!(world_barricade(&world, DOOR), None, "the last plank takes the barricade away");
}

fn world_barricade(
	world: &FlatWorld,
	index: usize,
) -> Option<Barricade> {
	state(world, index).barricade().copied()
}

// spec: doors-windows W4, W5, and the light switch.
#[test]
fn windows_curtains_and_switches_take_their_changes() {
	let (mut world, mut entities) = (world(), Entities::new());
	change(&mut world, &mut entities, WINDOW, StateChange::SmashGlass).expect("smash");
	let ObjectState::Window(window) = state(&world, WINDOW) else {
		panic!("a window")
	};
	assert!(window.smashed && window.is_passable());
	change(
		&mut world,
		&mut entities,
		CURTAIN,
		StateChange::SetCurtain {
			open: false,
		},
	)
	.expect("draw");
	assert_eq!(
		state(&world, CURTAIN),
		ObjectState::Curtain {
			open: false
		}
	);
	change(
		&mut world,
		&mut entities,
		SWITCH,
		StateChange::SwitchLight {
			on: true,
		},
	)
	.expect("switch");
	assert_eq!(
		state(&world, SWITCH),
		ObjectState::LightSwitch {
			on: true
		}
	);
}

#[test]
fn the_same_commands_give_the_same_states_and_revisions() {
	let run = || {
		let (mut world, mut entities) = (world(), Entities::new());
		let mut commands = WorldCommands::new();
		for (index, change) in [
			(DOOR, open_with(&[])),
			(WINDOW, StateChange::SmashGlass),
			(
				DOOR,
				StateChange::AddPlank {
					health: 900,
				},
			),
			(
				CURTAIN,
				StateChange::SetCurtain {
					open: false,
				},
			),
		] {
			commands.record(WorldEdit::ChangeObject {
				pos: here(),
				index,
				change,
			});
		}
		let applied = world.apply(&mut commands, &mut entities);
		assert!(applied.refused.is_empty());
		let states: Vec<ObjectState> = (0..7).map(|i| state(&world, i)).collect();
		(states, world.revision(), chunk_revision(&world, here()))
	};
	assert_eq!(run(), run());
}
