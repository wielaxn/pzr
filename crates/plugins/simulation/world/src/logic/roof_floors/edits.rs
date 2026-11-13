//! C31 d: the edits that give a square its roof floor.

use super::ground::Ground;
use crate::edit::{ListPlace, WorldEdit};
use crate::objects::ObjectKind;
use crate::terrain::{ObjectData, ObjectFlags};
use crate::view::{SpriteId, SquarePos};

/// Plants have this tile flag (the spelling of the tile files).
const PLANT_FLAG: &str = "vegitation";
/// The sheets that lay grass over a floor start like this.
const GRASS_OVERLAY_PREFIX: &str = "blends_grassoverlays";

/// An object that the floor replaces: a floor, a plant (not a tree) or a grass overlay sheet.
fn is_replaced_by_the_floor(
	ground: &Ground<'_>,
	sprite: SpriteId,
	kind: ObjectKind,
) -> bool {
	let is_plant = kind != ObjectKind::Tree
		&& ground.definition(sprite).is_some_and(|tile| tile.has_flag(PLANT_FLAG));
	ground.is_solid_floor_tile(sprite)
		|| is_plant
		|| ground.tiles().name(sprite).starts_with(GRASS_OVERLAY_PREFIX)
}

/// The indices of the square's objects that the floor replaces, highest first (so that removing one leaves the others in place).
fn replaced_indices(
	ground: &Ground<'_>,
	at: SquarePos,
) -> Vec<usize> {
	let Some(square) = ground.view().square(at) else {
		return Vec::new();
	};
	let mut indices: Vec<usize> = square
		.objects()
		.enumerate()
		.filter(|(_, object)| is_replaced_by_the_floor(ground, object.sprite(), object.kind()))
		.map(|(index, _)| index)
		.collect();
	indices.reverse();
	indices
}

/// The edits for one floor: make the square when it is missing, take away what the floor replaces, put the floor at the end of the list.
pub(super) fn floor_edits(
	ground: &Ground<'_>,
	at: SquarePos,
	sprite: SpriteId,
) -> Vec<WorldEdit> {
	let mut edits = Vec::new();
	if !ground.world_keeps_square(at) {
		edits.push(WorldEdit::CreateSquare {
			pos: at,
		});
	}
	for index in replaced_indices(ground, at) {
		edits.push(WorldEdit::RemoveObject {
			pos: at,
			index,
		});
	}
	edits.push(WorldEdit::PlaceObject {
		pos: at,
		at: ListPlace::End,
		object: ObjectData {
			sprite,
			kind: ObjectKind::Plain,
			flags: ObjectFlags::NONE,
			attached: Box::new([]),
		},
	});
	edits
}
