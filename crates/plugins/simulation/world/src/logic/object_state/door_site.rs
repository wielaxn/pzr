//! Doors as the squares hold them: where a door stands, what its sprite says about it (the properties the toggle reads), its open
//! and shut pictures and the leaves that open with it (spec `spec/sim/world-interaction.md` WI5 to WI8, `spec/data/tile-definitions.md` D1).
//!
//! Reads only; the state is changed by the world's edits.

use super::ObjectState;
use super::door::DoorState;
use super::door_toggle::{DoorToggleFacts, GarageSide};
use crate::objects::ObjectKind;
use crate::view::{ObjectRef, SpriteId, SquarePos, WorldView};

const DOOR_NORTH_FLAG: &str = "doorN";
const HOPPABLE_NORTH_FLAG: &str = "HoppableN";
const HOPPABLE_WEST_FLAG: &str = "HoppableW";
const OPEN_FLAG: &str = "open";
const FORCE_LOCKED_PROPERTY: &str = "forceLocked";
const GARAGE_PROPERTY: &str = "GarageDoor";
const DOUBLE_PROPERTY: &str = "DoubleDoor";
const INTERIOR_SIDE_PROPERTY: &str = "InteriorSide";
const SOUND_PROPERTY: &str = "DoorSound";

/// The tile number step from a plain door's shut picture to its open one.
const PLAIN_OPEN_STEP: i32 = 2;
/// The step for one leaf of a double door.
const DOUBLE_OPEN_STEP: i32 = 4;
/// The step for one leaf of a garage door.
const GARAGE_OPEN_STEP: i32 = 8;
/// A double door has two leaves side by side.
const DOUBLE_REACH: i32 = 1;
/// A garage door is a row of two to six leaves (the map holds doors of two, three, four and five); the walk along a row stops at this many squares
/// either way, whatever the map holds.
const GARAGE_WALK_LIMIT: i32 = 8;
/// The leaf numbers repeat for the open pictures (4 to 6): a leaf's place in its door is its number counted from the closed ones (1 to 3).
const GARAGE_LEAF_NUMBERS: i32 = 3;
/// The leaf that ends a garage door where the coordinate grows: the right leaf (3) of a door in a north edge, the left leaf (1) of a door in a west edge.
const NORTH_DOOR_LAST_LEAF: i32 = 3;
const WEST_DOOR_LAST_LEAF: i32 = 1;

/// Where a door is: the square that holds its edge, its place in that square's list, and which of the square's two edges it is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DoorSite {
	pub square: SquarePos,
	pub index: usize,
	pub north: bool,
}

/// What a door's sprite says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoorSprite {
	pub id: SpriteId,
	pub force_locked: bool,
	pub hoppable: bool,
	pub garage: bool,
	pub interior_side: bool,
	/// The leaf number of a double door (1 to 8), when it is one.
	pub double_leaf: Option<i32>,
	/// The leaf number of a garage door (1 to 6), when it is one.
	pub garage_leaf: Option<i32>,
	/// The prefix of the door's sound names (`DoorSound`), empty when the sprite has none.
	pub sound: String,
	pub shows_open: bool,
}

/// A door found in a square.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DoorFound {
	pub site: DoorSite,
	pub sprite: DoorSprite,
	pub state: DoorState,
}

/// The door at this place of a square's list; `None` when the object there is not a door.
pub fn door_at(
	world: &dyn WorldView,
	square: SquarePos,
	index: usize,
) -> Option<DoorFound> {
	let object = world.square(square)?.object(index)?;
	door_of(world, square, index, object)
}

fn door_of(
	world: &dyn WorldView,
	square: SquarePos,
	index: usize,
	object: ObjectRef<'_>,
) -> Option<DoorFound> {
	if object.kind() != ObjectKind::Door {
		return None;
	}
	let ObjectState::Door(state) = object.state(world.tiles()) else {
		return None;
	};
	let sprite = door_sprite(world, object.sprite());
	let north = faces_north(world, &sprite);
	Some(DoorFound {
		site: DoorSite {
			square,
			index,
			north,
		},
		sprite,
		state,
	})
}

/// Whether the door is on the north edge of its square. An open leaf of a double door is drawn turned (tile definitions D1: its picture is of the other
/// orientation), so the door's edge is that of its shut picture.
fn faces_north(
	world: &dyn WorldView,
	sprite: &DoorSprite,
) -> bool {
	let shut = if sprite.shows_open {
		other_picture(world, sprite).unwrap_or(sprite.id)
	} else {
		sprite.id
	};
	world.tiles().sprite(shut).is_some_and(|definition| definition.has_flag(DOOR_NORTH_FLAG))
}

/// The first door on the edge `north` (else west) of a square.
pub fn door_on_edge(
	world: &dyn WorldView,
	square: SquarePos,
	north: bool,
) -> Option<DoorFound> {
	let found = world.square(square)?;
	found
		.objects()
		.enumerate()
		.filter_map(|(index, object)| door_of(world, square, index, object))
		.find(|door| door.site.north == north)
}

/// What the sprite says about a door.
pub fn door_sprite(
	world: &dyn WorldView,
	id: SpriteId,
) -> DoorSprite {
	let definition = world.tiles().sprite(id);
	let flag = |name: &str| definition.is_some_and(|d| d.has_flag(name));
	let property = |name: &str| definition.and_then(|d| d.property(name));
	let number = |name: &str| property(name).and_then(|text| text.trim().parse::<i32>().ok());
	let north = flag(DOOR_NORTH_FLAG);
	DoorSprite {
		id,
		force_locked: property(FORCE_LOCKED_PROPERTY).is_some(),
		hoppable: flag(if north {
			HOPPABLE_NORTH_FLAG
		} else {
			HOPPABLE_WEST_FLAG
		}),
		garage: property(GARAGE_PROPERTY).is_some(),
		interior_side: property(INTERIOR_SIDE_PROPERTY).is_some(),
		double_leaf: number(DOUBLE_PROPERTY),
		garage_leaf: number(GARAGE_PROPERTY),
		sound: property(SOUND_PROPERTY).unwrap_or_default().to_owned(),
		shows_open: flag(OPEN_FLAG),
	}
}

/// D1: the other picture of a door: the open one of a shut picture and the shut one of an open picture. A double door's leaves are four tiles
/// apart and a garage door's eight, a plain door's two, in the same tile set. `None` when the table has no such tile or it shows the same state.
pub fn other_picture(
	world: &dyn WorldView,
	sprite: &DoorSprite,
) -> Option<SpriteId> {
	let tiles = world.tiles();
	let name = tiles.name(sprite.id);
	let (set, number) = name.rsplit_once('_')?;
	let number: i32 = number.parse().ok()?;
	let step = if sprite.double_leaf.is_some() {
		DOUBLE_OPEN_STEP
	} else if sprite.garage {
		GARAGE_OPEN_STEP
	} else {
		PLAIN_OPEN_STEP
	};
	let signed = if sprite.shows_open {
		-step
	} else {
		step
	};
	let other = tiles.id(&format!("{set}_{}", number + signed))?;
	let shows_open = tiles.sprite(other)?.has_flag(OPEN_FLAG);
	(shows_open != sprite.shows_open).then_some(other)
}

/// The leaves that open and close together with the door: the other leaf of a double door beside it on its edge, the other leaves of a garage
/// door. The door itself is not in the list.
pub fn other_leaves(
	world: &dyn WorldView,
	door: &DoorFound,
) -> Vec<DoorFound> {
	if door.sprite.double_leaf.is_some() {
		return other_leaf_of_double_door(world, door).into_iter().collect();
	}
	if door.sprite.garage_leaf.is_some() {
		return other_leaves_of_garage_door(world, door);
	}
	Vec::new()
}

/// The square `step` squares along the door's edge from the door's own.
fn along_the_edge(
	door: &DoorFound,
	step: i32,
) -> SquarePos {
	let at = door.site.square;
	if door.site.north {
		SquarePos::new(at.x + step, at.y, at.z)
	} else {
		SquarePos::new(at.x, at.y + step, at.z)
	}
}

fn other_leaf_of_double_door(
	world: &dyn WorldView,
	door: &DoorFound,
) -> Option<DoorFound> {
	[-DOUBLE_REACH, DOUBLE_REACH]
		.into_iter()
		.filter_map(|step| door_on_edge(world, along_the_edge(door, step), door.site.north))
		.find(|candidate| is_partner_leaf(&door.sprite, &candidate.sprite))
}

/// Whether `other` is the other leaf of the pair `door` belongs to.
fn is_partner_leaf(
	door: &DoorSprite,
	other: &DoorSprite,
) -> bool {
	match (door.double_leaf, other.double_leaf) {
		(Some(mine), Some(theirs)) => partner_of_double_leaf(mine) == theirs,
		_ => false,
	}
}

/// Every other leaf of the garage door `door` is a leaf of: the row of leaves along its edge that the leaf numbers show to be one door, both ways
/// from the leaf asked, in the same state of open and shut.
fn other_leaves_of_garage_door(
	world: &dyn WorldView,
	door: &DoorFound,
) -> Vec<DoorFound> {
	let mut leaves = Vec::new();
	for direction in [-1, 1] {
		let mut previous = door.clone();
		for step in 1..=GARAGE_WALK_LIMIT {
			let beside = along_the_edge(door, direction * step);
			let Some(candidate) = door_on_edge(world, beside, door.site.north) else {
				break;
			};
			if !continues_the_garage_door(&previous, &candidate, direction) {
				break;
			}
			leaves.push(candidate.clone());
			previous = candidate;
		}
	}
	leaves
}

/// Whether `next`, the square after `previous` going `direction` along the edge, holds a leaf of the same garage door in the same state: a door
/// ends at its last leaf, the right one in a north edge and the left one in a west edge (the row grows the other way there), and the next door's
/// first leaf stands right after it.
fn continues_the_garage_door(
	previous: &DoorFound,
	next: &DoorFound,
	direction: i32,
) -> bool {
	let (Some(previous_leaf), Some(next_leaf)) =
		(previous.sprite.garage_leaf, next.sprite.garage_leaf)
	else {
		return false;
	};
	let same_state = is_closed_picture_number(previous_leaf) == is_closed_picture_number(next_leaf);
	let first_in_row = if direction > 0 {
		previous_leaf
	} else {
		next_leaf
	};
	let door_ends_after_first =
		place_in_door(first_in_row) == last_leaf_where_the_row_grows(previous.site.north);
	same_state && !door_ends_after_first
}

/// The leaf numbers 1 to 3 belong to a shut door's pictures, 4 to 6 to an open one's.
fn is_closed_picture_number(leaf: i32) -> bool {
	leaf <= GARAGE_LEAF_NUMBERS
}

/// A leaf's place in its door, 1 to 3, whether its picture is the shut or the open one.
fn place_in_door(leaf: i32) -> i32 {
	(leaf - 1) % GARAGE_LEAF_NUMBERS + 1
}

fn last_leaf_where_the_row_grows(north: bool) -> i32 {
	if north {
		NORTH_DOOR_LAST_LEAF
	} else {
		WEST_DOOR_LAST_LEAF
	}
}

/// Leaves 1 and 2, 3 and 4, 5 and 6, 7 and 8 make a pair.
fn partner_of_double_leaf(leaf: i32) -> i32 {
	if leaf % 2 == 1 {
		leaf + 1
	} else {
		leaf - 1
	}
}

/// WI8: a door is blocked when the square that holds it is solid, is solid but see-through, or holds a tree. (A vehicle's shape is not
/// modelled: there are no vehicles in the world yet.)
pub fn is_obstructed(
	world: &dyn WorldView,
	site: &DoorSite,
) -> bool {
	let Some(square) = world.square(site.square) else {
		return false;
	};
	square.flags().has(crate::terrain::SquareFlags::SOLID)
		|| square.objects().any(|object| {
			object.kind() == ObjectKind::Tree
				|| world.tiles().walk_facts(object.sprite()).solid_trans
		})
}

/// The character and the world round a door, for the toggle's facts.
#[derive(Debug, Clone, Copy)]
pub struct Toggler {
	/// The square the character stands on.
	pub square: SquarePos,
	/// Where in the world the character stands (east, south).
	pub at: (f64, f64),
	/// A player: the inside rule applies to players only.
	pub is_player: bool,
}

/// The facts the toggle reads, worked out from the world for `door` (WI5 steps 2, 3, 6 and WI8).
pub fn toggle_facts<'a>(
	world: &dyn WorldView,
	door: &DoorFound,
	toggler: &Toggler,
	keys: &'a [i32],
) -> DoorToggleFacts<'a> {
	// pzr:dev D515 no building of the world has a key number yet, no vehicle can block a door, and the leaves of a double door are its neighbour along the edge with the partner number and those of a garage door the row of leaves along the edge that the leaf numbers show to be one door (not measured), where the original takes the building's number, tests the vehicles and knows its leaves
	let leaves = other_leaves(world, door);
	let obstructed = is_obstructed(world, &door.site)
		|| leaves.iter().any(|leaf| is_obstructed(world, &leaf.site));
	DoorToggleFacts {
		door: door.state,
		force_locked: door.sprite.force_locked,
		hoppable: door.sprite.hoppable,
		garage: door.sprite.garage.then(|| GarageSide {
			has_interior_side: door.sprite.interior_side,
			player_on_larger_side: player_on_larger_side(&door.site, toggler.at),
		}),
		building_key: None,
		player_in_room_of_door: toggler.is_player && stands_in_room_of(world, &door.site, toggler),
		keys,
		obstructed,
	}
}

/// WI5 step 6: `y >= door y` for a north edge, `x >= door x` for a west edge.
fn player_on_larger_side(
	site: &DoorSite,
	at: (f64, f64),
) -> bool {
	if site.north {
		at.1 >= f64::from(site.square.y)
	} else {
		at.0 >= f64::from(site.square.x)
	}
}

/// WI5 step 3: the character's square has a room, and it is the room of the door's own square or of the square across the edge.
fn stands_in_room_of(
	world: &dyn WorldView,
	site: &DoorSite,
	toggler: &Toggler,
) -> bool {
	let Some(own) = world.room_at(toggler.square) else {
		return false;
	};
	let across = if site.north {
		SquarePos::new(site.square.x, site.square.y - 1, site.square.z)
	} else {
		SquarePos::new(site.square.x - 1, site.square.y, site.square.z)
	};
	[site.square, across]
		.into_iter()
		.any(|side| world.room_at(side).is_some_and(|r| r.id == own.id))
}
