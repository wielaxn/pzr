//! The edits a door toggle makes to the world (spec world-interaction WI5 step 7 and 8): the door's new state, its new picture when it opened or
//! shut, and the same for every leaf that moves with it.

use super::ObjectState;
use super::door::{DoorLock, DoorState};
use super::door_site::{DoorFound, other_leaves, other_picture};
use super::door_toggle::DoorToggle;
use crate::edit::WorldEdit;
use crate::view::WorldView;

/// The edits that turn `door` into what `result` says. A refused toggle that still changed the door (its key number, its lock) gives the state
/// edit alone; a toggle that opened or shut it gives the state and picture of the door and of its other leaves.
pub fn toggle_edits(
	world: &dyn WorldView,
	door: &DoorFound,
	result: &DoorToggle,
) -> Vec<WorldEdit> {
	let mut edits = Vec::new();
	if result.door != door.state {
		edits.push(set_state(door, result.door));
	}
	if result.flipped {
		edits.extend(picture_edit(world, door, result.door.open));
		for leaf in other_leaves(world, door) {
			let state = DoorState {
				open: result.door.open,
				lock: DoorLock::Unlocked,
				..leaf.state
			};
			edits.push(set_state(&leaf, state));
			edits.extend(picture_edit(world, &leaf, state.open));
		}
	}
	edits
}

/// The edits of `ToggleDoorSilent`: one leaf flips, with no test of key, obstruction or lock.
pub fn flip_one_leaf_edits(
	world: &dyn WorldView,
	door: &DoorFound,
) -> Vec<WorldEdit> {
	let state = DoorState {
		open: !door.state.open,
		..door.state
	};
	let mut edits = vec![set_state(door, state)];
	edits.extend(picture_edit(world, door, state.open));
	edits
}

fn set_state(
	door: &DoorFound,
	state: DoorState,
) -> WorldEdit {
	WorldEdit::SetObjectState {
		pos: door.site.square,
		index: door.site.index,
		state: ObjectState::Door(state),
	}
}

/// The picture of the door in its new state, when the table has one that shows it (a door the table has no pair for keeps its picture).
fn picture_edit(
	world: &dyn WorldView,
	door: &DoorFound,
	open: bool,
) -> Option<WorldEdit> {
	if door.sprite.shows_open == open {
		return None;
	}
	let sprite = other_picture(world, &door.sprite)?;
	Some(WorldEdit::ReplaceSprite {
		pos: door.site.square,
		index: door.site.index,
		sprite,
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::fake::{FlatObject, FlatWorld, flat_catalog_with_values};
	use crate::object_state::door_site::door_on_edge;
	use crate::object_state::door_toggle::{DoorToggleFacts, toggle_door};
	use crate::objects::ObjectKind;
	use crate::tiles::TileCatalog;
	use crate::view::SquarePos;

	fn catalog() -> TileCatalog {
		flat_catalog_with_values(&[
			("floor_0", &["solidfloor"], &[]),
			("door_0", &["doorN", "collideN"], &[]),
			("door_2", &["doorN", "open"], &[]),
			("double_4", &["doorN", "collideN"], &[("DoubleDoor", "1")]),
			("double_5", &["doorN", "collideN"], &[("DoubleDoor", "2")]),
		])
	}

	fn world() -> FlatWorld {
		let door =
			|name| [FlatObject::plain("floor_0"), FlatObject::of_kind(name, ObjectKind::Door)];
		FlatWorld::new(catalog())
			.with_square((3, 3, 0), &door("door_0"))
			.with_square((6, 3, 0), &door("double_4"))
			.with_square((7, 3, 0), &door("double_5"))
	}

	fn toggled(
		world: &FlatWorld,
		x: i32,
	) -> (DoorFound, Vec<WorldEdit>) {
		let door = door_on_edge(world, SquarePos::new(x, 3, 0), true).unwrap();
		let facts = DoorToggleFacts {
			door: door.state,
			force_locked: false,
			hoppable: false,
			garage: None,
			building_key: None,
			player_in_room_of_door: false,
			keys: &[],
			obstructed: false,
		};
		let result = toggle_door(&facts);
		let edits = toggle_edits(world, &door, &result);
		(door, edits)
	}

	// spec: WI5 step 8: the state flips and the picture becomes the open one.
	#[test]
	fn opening_a_plain_door_sets_its_state_and_swaps_its_picture() {
		let world = world();
		let (_, edits) = toggled(&world, 3);
		assert_eq!(edits.len(), 2);
		assert!(matches!(
			&edits[0],
			WorldEdit::SetObjectState {
				state: ObjectState::Door(DoorState {
					open: true,
					..
				}),
				..
			}
		));
		assert!(matches!(&edits[1], WorldEdit::ReplaceSprite { .. }));
	}

	// spec: WI5 step 7: the leaves move together.
	#[test]
	fn opening_one_leaf_of_a_double_door_opens_the_other_with_it() {
		let world = world();
		let (_, edits) = toggled(&world, 6);
		let states = edits.iter().filter(|e| matches!(e, WorldEdit::SetObjectState { .. })).count();
		let pictures =
			edits.iter().filter(|e| matches!(e, WorldEdit::ReplaceSprite { .. })).count();
		assert_eq!(
			(states, pictures),
			(2, 0),
			"the test world has no open pictures for the leaves"
		);
	}

	#[test]
	fn a_refused_toggle_that_changed_nothing_makes_no_edit() {
		let world = world();
		let door = door_on_edge(&world, SquarePos::new(3, 3, 0), true).unwrap();
		let barred = DoorToggle {
			door: door.state,
			flipped: false,
			sounds: Vec::new(),
			warning: None,
			shake: true,
		};
		assert!(toggle_edits(&world, &door, &barred).is_empty());
	}

	#[test]
	fn silent_flip_moves_one_leaf_only() {
		let world = world();
		let door = door_on_edge(&world, SquarePos::new(6, 3, 0), true).unwrap();
		let edits = flip_one_leaf_edits(&world, &door);
		assert!(matches!(
			&edits[0],
			WorldEdit::SetObjectState { pos, state: ObjectState::Door(DoorState { open: true, .. }), .. }
				if pos.x == 6
		));
		assert_eq!(edits.len(), 1);
	}
}
