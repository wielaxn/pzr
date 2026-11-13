//! The roof floors: when a player stands over a room, the squares of the roof level above it get a floor, once per room (spec
//! `spec/render/cutaway.md` C31, `spec/data/map-files.md` O18).
//!
//! The map files hold the pitched pieces of many roofs with nothing under them. The rule is a pure plan over a read-only world: which
//! room the player's square is over ([`trigger`]), which square of each column of the room gets the floor ([`column`]), and which picture
//! ([`floor_sprites`]); the plan is a list of edits that a host applies, and the room's mark ([`WorldView::is_roof_fixed`]) is one of
//! them. The facts of the changed squares are read fresh by whoever caches them (the chunk's revision rises with every edit), so the roof
//! room of C28 forms on the new floors.

mod column;
mod edits;
mod floor_sprites;
mod ground;
mod open_edges;
mod roof_tiles;
#[cfg(test)]
mod tests;
mod trigger;

use std::collections::BTreeSet;

use pz_data_maps::Room;

use crate::edit::{EditableWorld, WorldCommands, WorldEdit};
use crate::types::Entities;
use crate::view::{RoomId, SquarePos, WorldView};
use column::floor_place;
use edits::floor_edits;
use floor_sprites::FloorSprites;
use ground::Ground;

/// What a player standing over a room adds to the world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoofFloorPlan {
	/// The room below the player, to be marked fixed.
	pub room: RoomId,
	/// The edits that add the floors, then mark the room.
	pub edits: Vec<WorldEdit>,
	/// How many squares get a floor.
	pub floors: usize,
}

/// The squares of the room's rectangles that exist, once each.
fn squares_of_room(
	ground: &Ground<'_>,
	room: &Room,
) -> BTreeSet<(i32, i32)> {
	room.rects
		.iter()
		.flat_map(|rect| {
			(rect.y..rect.y + rect.height)
				.flat_map(move |y| (rect.x..rect.x + rect.width).map(move |x| (x, y)))
		})
		.filter(|&(x, y)| ground.has_square(SquarePos::new(x, y, room.level)))
		.collect()
}

/// C31 b to d for one room: the floors of its columns and the mark.
fn plan_for_room(
	ground: &Ground<'_>,
	room: &Room,
) -> RoofFloorPlan {
	let sprites = FloorSprites::read(ground);
	let mut edits = Vec::new();
	let mut floors = 0;
	for xy in squares_of_room(ground, room) {
		let Some(place) = floor_place(ground, room, xy) else {
			continue;
		};
		let Some(floor) = sprites.for_roof_tile(ground, place.roof_tile) else {
			continue;
		};
		edits.extend(floor_edits(ground, place.at, floor));
		floors += 1;
	}
	edits.push(WorldEdit::FixRoofRoom {
		room: RoomId(room.id),
	});
	RoofFloorPlan {
		room: RoomId(room.id),
		edits,
		floors,
	}
}

/// C31 a: what a player whose square is `player` adds to the world: the roof floors of the room below him when he stands above ground
/// on a square with no floor and no room and the room has not been fixed; nothing otherwise.
pub fn plan_roof_floors(
	view: &dyn WorldView,
	player: SquarePos,
) -> Option<RoofFloorPlan> {
	let ground = Ground::new(view);
	let room = trigger::room_below(&ground, player)?;
	if view.is_roof_fixed(RoomId(room.id)) {
		return None;
	}
	Some(plan_for_room(&ground, room))
}

/// The name of the floor sprite the install's tile data gives a roof group (0 for none, 1 to 10): the picture of C31 c. `None` when the data has
/// no such tile.
pub fn floor_sprite_name(
	view: &dyn WorldView,
	group: u32,
) -> Option<String> {
	let ground = Ground::new(view);
	let sprite = FloorSprites::read(&ground).of_group(group)?;
	Some(view.tiles().name(sprite).to_owned())
}

/// For a host that holds the world exclusively (a render harness, a test): plans the roof floors for a player at `player` and applies them
/// at once. Returns what was added, `None` when the player's square triggers nothing.
pub fn add_roof_floors(
	world: &mut impl EditableWorld,
	entities: &mut Entities,
	player: SquarePos,
) -> Option<RoofFloorPlan> {
	let plan = plan_roof_floors(&*world, player)?;
	let mut commands = WorldCommands::new();
	plan.edits.iter().for_each(|edit| commands.record(edit.clone()));
	world.apply(&mut commands, entities);
	Some(plan)
}
