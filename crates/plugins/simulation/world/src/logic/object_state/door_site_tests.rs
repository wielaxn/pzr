//! Tests of the door facts over a hand-built world (spec world-interaction WI5 to WI8, tile-definitions D1).

use super::*;
use crate::fake::{FlatObject, FlatWorld, ValuedTile, flat_catalog_with_values};
use crate::objects::ObjectKind;
use crate::view::{SquarePos, WorldView};

const TILES: &[ValuedTile<'static>] = &[
	("floor_0", &["solidfloor"], &[]),
	("door_0", &["doorN", "collideN"], &[("DoorSound", "House")]),
	("door_1", &["doorW", "collideW"], &[("DoorSound", "House")]),
	("door_2", &["doorN", "open"], &[]),
	("door_3", &["doorW", "open"], &[]),
	("crate_0", &["solid"], &[]),
	("gate_0", &["doorN", "collideN", "HoppableN"], &[]),
	("gate_1", &["doorN", "open"], &[]),
	("double_4", &["doorN", "collideN"], &[("DoubleDoor", "1")]),
	("double_5", &["doorN", "collideN"], &[("DoubleDoor", "2")]),
	("double_8", &["doorN", "open"], &[("DoubleDoor", "5")]),
	("double_9", &["doorN", "open"], &[("DoubleDoor", "6")]),
	("garage_0", &["doorN", "collideN"], &[("GarageDoor", "1"), ("InteriorSide", "1")]),
	("garage_1", &["doorN", "collideN"], &[("GarageDoor", "2"), ("InteriorSide", "1")]),
	("garage_2", &["doorN", "collideN"], &[("GarageDoor", "3"), ("InteriorSide", "1")]),
	("garage_8", &["doorN", "open"], &[("GarageDoor", "4")]),
	("garage_w3", &["doorW", "collideW"], &[("GarageDoor", "3")]),
	("garage_w2", &["doorW", "collideW"], &[("GarageDoor", "2")]),
	("garage_w1", &["doorW", "collideW"], &[("GarageDoor", "1")]),
	("prison_0", &["doorN", "collideN"], &[("forceLocked", "1")]),
];

fn door(sprite: &str) -> FlatObject {
	FlatObject::of_kind(sprite, ObjectKind::Door)
}

fn pos(
	x: i32,
	y: i32,
) -> SquarePos {
	SquarePos::new(x, y, 0)
}

fn world(squares: &[((i32, i32), Vec<FlatObject>)]) -> FlatWorld {
	squares.iter().fold(
		FlatWorld::new(flat_catalog_with_values(TILES)),
		|world, ((x, y), objects)| {
			let mut all = vec![FlatObject::plain("floor_0")];
			all.extend(objects.iter().cloned());
			world.with_square((*x, *y, 0), &all)
		},
	)
}

fn found(
	world: &FlatWorld,
	square: SquarePos,
	north: bool,
) -> DoorFound {
	door_on_edge(world, square, north).expect("a door on the edge")
}

#[test]
fn a_door_is_found_on_its_own_edge_with_its_place_in_the_list() {
	let world = world(&[((3, 3), vec![door("door_0"), door("door_1")])]);
	let north = found(&world, pos(3, 3), true);
	assert_eq!((north.site.index, north.site.north), (1, true));
	assert_eq!(north.sprite.sound, "House");
	let west = found(&world, pos(3, 3), false);
	assert_eq!((west.site.index, west.site.north), (2, false));
	assert!(door_on_edge(&world, pos(3, 4), true).is_none());
	assert!(door_at(&world, pos(3, 3), 0).is_none(), "the floor is no door");
	assert_eq!(door_at(&world, pos(3, 3), 1), Some(north));
}

#[test]
fn a_shut_door_picture_has_its_open_one_two_tiles_on_and_back() {
	let world = world(&[((3, 3), vec![door("door_0")])]);
	let shut = found(&world, pos(3, 3), true).sprite;
	let open = other_picture(&world, &shut).expect("an open picture");
	assert_eq!(world.tiles().name(open), "door_2");
	let back = door_sprite(&world, open);
	assert!(back.shows_open);
	assert_eq!(world.tiles().name(other_picture(&world, &back).expect("a shut one")), "door_0");
}

#[test]
fn a_double_leaf_flips_four_tiles_on_and_a_garage_leaf_eight() {
	let world = world(&[((3, 3), vec![door("double_4"), door("garage_0")])]);
	let double = door_sprite(&world, world.tiles().id("double_4").unwrap());
	assert_eq!(world.tiles().name(other_picture(&world, &double).unwrap()), "double_8");
	let garage = door_sprite(&world, world.tiles().id("garage_0").unwrap());
	assert_eq!(world.tiles().name(other_picture(&world, &garage).unwrap()), "garage_8");
}

#[test]
fn a_door_whose_other_picture_is_missing_has_none() {
	let world = world(&[((3, 3), vec![door("prison_0")])]);
	assert_eq!(other_picture(&world, &found(&world, pos(3, 3), true).sprite), None);
}

#[test]
fn the_other_leaf_of_a_double_door_stands_beside_it_on_the_edge_and_opens_with_it() {
	let world = world(&[((3, 3), vec![door("double_4")]), ((4, 3), vec![door("double_5")])]);
	let left = found(&world, pos(3, 3), true);
	let right = found(&world, pos(4, 3), true);
	assert_eq!(other_leaves(&world, &left), std::slice::from_ref(&right));
	assert_eq!(other_leaves(&world, &right), [left]);
}

#[test]
fn the_other_leaves_of_a_garage_door_are_its_neighbours_of_the_same_set() {
	let world = world(&[
		((3, 3), vec![door("garage_0")]),
		((4, 3), vec![door("garage_1")]),
		((5, 3), vec![door("garage_2")]),
	]);
	let middle = found(&world, pos(4, 3), true);
	assert_eq!(other_leaves(&world, &middle).len(), 2);
	assert_eq!(other_leaves(&world, &found(&world, pos(3, 3), true)).len(), 2);
}

// spec: world-interaction WI5 step 7 (a garage door moves as one door); the map holds doors of two, three, four and five leaves.
#[test]
fn every_leaf_of_a_four_leaf_garage_door_in_a_west_edge_opens_with_any_one_of_them() {
	let row = [(3, "garage_w3"), (4, "garage_w2"), (5, "garage_w2"), (6, "garage_w1")];
	let world = world(&row.map(|(y, sprite)| ((3, y), vec![door(sprite)])));
	for (y, _) in row {
		let asked = found(&world, pos(3, y), false);
		let mut others: Vec<i32> =
			other_leaves(&world, &asked).iter().map(|leaf| leaf.site.square.y).collect();
		others.sort_unstable();
		let expected: Vec<i32> = row.iter().map(|(at, _)| *at).filter(|at| *at != y).collect();
		assert_eq!(others, expected, "leaf at y {y}");
	}
}

#[test]
fn every_leaf_of_a_four_leaf_garage_door_in_a_north_edge_opens_with_any_one_of_them() {
	let row = [(3, "garage_0"), (4, "garage_1"), (5, "garage_1"), (6, "garage_2")];
	let world = world(&row.map(|(x, sprite)| ((x, 3), vec![door(sprite)])));
	for (x, _) in row {
		let asked = found(&world, pos(x, 3), true);
		assert_eq!(other_leaves(&world, &asked).len(), 3, "leaf at x {x}");
	}
}

#[test]
fn the_leaves_of_a_garage_door_stop_at_its_last_leaf_where_a_second_door_begins() {
	let world = world(&[
		((3, 3), vec![door("garage_0")]),
		((4, 3), vec![door("garage_1")]),
		((5, 3), vec![door("garage_2")]),
		((6, 3), vec![door("garage_0")]),
		((7, 3), vec![door("garage_1")]),
		((8, 3), vec![door("garage_2")]),
	]);
	let mut others: Vec<i32> = other_leaves(&world, &found(&world, pos(5, 3), true))
		.iter()
		.map(|leaf| leaf.site.square.x)
		.collect();
	others.sort_unstable();
	assert_eq!(others, [3, 4], "the three leaves of the first door only");
}

#[test]
fn a_shut_leaf_does_not_open_with_an_open_leaf_beside_it() {
	let world = world(&[
		((3, 3), vec![door("garage_0")]),
		((4, 3), vec![door("garage_1")]),
		((5, 3), vec![door("garage_8")]),
	]);
	let first = found(&world, pos(3, 3), true);
	assert_eq!(other_leaves(&world, &first).len(), 1, "only the middle leaf, in the same state");
}

#[test]
fn a_plain_door_has_no_other_leaves() {
	let world = world(&[((3, 3), vec![door("door_0")]), ((4, 3), vec![door("door_0")])]);
	assert!(other_leaves(&world, &found(&world, pos(3, 3), true)).is_empty());
}

#[test]
fn a_solid_square_obstructs_its_door_and_a_clear_one_does_not() {
	let world = world(&[
		((3, 3), vec![door("door_0"), FlatObject::plain("crate_0")]),
		((6, 3), vec![door("door_0")]),
	]);
	assert!(is_obstructed(&world, &found(&world, pos(3, 3), true).site));
	assert!(!is_obstructed(&world, &found(&world, pos(6, 3), true).site));
}

fn toggler(
	world: &FlatWorld,
	at: (f64, f64),
) -> Toggler {
	let _ = world;
	Toggler {
		square: pos(at.0.floor() as i32, at.1.floor() as i32),
		at,
		is_player: true,
	}
}

#[test]
fn the_garage_side_is_the_players_coordinate_against_the_doors_line() {
	let world = world(&[((3, 3), vec![door("garage_0")])]);
	let garage = found(&world, pos(3, 3), true);
	let from = |at| toggle_facts(&world, &garage, &toggler(&world, at), &[]).garage.unwrap();
	assert!(from((3.5, 3.5)).player_on_larger_side);
	assert!(!from((3.5, 2.5)).player_on_larger_side);
	assert!(from((3.5, 3.5)).has_interior_side);
}

#[test]
fn a_player_in_the_room_on_either_side_of_the_door_is_inside_and_one_outdoors_is_not() {
	// the room is the square north of the door's square (3,3): (3,2)
	let world = world(&[((3, 3), vec![door("door_0")]), ((3, 2), vec![]), ((3, 4), vec![])])
		.with_rooms(&[("kitchen", 0, vec![[3, 2, 1, 1]])]);
	let door = found(&world, pos(3, 3), true);
	let inside = toggle_facts(&world, &door, &toggler(&world, (3.5, 2.5)), &[]);
	let outside = toggle_facts(&world, &door, &toggler(&world, (3.5, 4.5)), &[]);
	assert!(inside.player_in_room_of_door);
	assert!(!outside.player_in_room_of_door);
	let zombie = Toggler {
		is_player: false,
		..toggler(&world, (3.5, 2.5))
	};
	assert!(!toggle_facts(&world, &door, &zombie, &[]).player_in_room_of_door);
}

#[test]
fn a_gate_a_force_locked_door_and_the_doors_state_come_from_the_sprite_and_the_square() {
	let world = world(&[((3, 3), vec![door("gate_0"), door("prison_0")])]);
	let gate = found(&world, pos(3, 3), true);
	assert!(gate.sprite.hoppable);
	let prison = door_at(&world, pos(3, 3), 2).unwrap();
	assert!(prison.sprite.force_locked);
	let facts = toggle_facts(&world, &prison, &toggler(&world, (3.5, 3.5)), &[7]);
	assert!(facts.force_locked && !facts.hoppable && facts.keys == [7]);
	assert_eq!(facts.door, DoorState::default());
}
