//! The questions the roof-floor rule asks of the squares around a room: does a square exist, what room is it in, what floor and
//! stairs does it hold (spec `spec/render/cutaway.md` C31).

use pz_data_maps::Room;
use pz_data_tiles::Sprite;

use crate::tiles::TileCatalog;
use crate::view::{SpriteId, SquarePos, WorldView};

/// The flag of a tile that is a floor a player can stand on.
const SOLID_FLOOR_FLAG: &str = "solidfloor";
/// C31: a square counts as existing when it or one of its eight neighbours on its level holds a tile.
const NEIGHBOUR_REACH: i32 = 1;

/// A read-only look at the world for the roof-floor rule.
pub(super) struct Ground<'a> {
	view: &'a dyn WorldView,
}

impl<'a> Ground<'a> {
	pub(super) fn new(view: &'a dyn WorldView) -> Ground<'a> {
		Ground {
			view,
		}
	}

	pub(super) fn view(&self) -> &'a dyn WorldView {
		self.view
	}

	pub(super) fn tiles(&self) -> &'a TileCatalog {
		self.view.tiles()
	}

	/// The definition of a sprite, when the tile data has one.
	pub(super) fn definition(
		&self,
		sprite: SpriteId,
	) -> Option<&'a Sprite> {
		self.tiles().sprite(sprite)
	}

	/// The square holds a tile. A square the world keeps empty (the run of empty squares of a map file) is none for this rule: the
	/// squares of the map that count are the ones with a tile on them.
	pub(super) fn has_square(
		&self,
		at: SquarePos,
	) -> bool {
		self.view.square(at).is_some_and(|square| square.object_count() > 0)
	}

	/// The world keeps a square here, with or without a tile.
	pub(super) fn world_keeps_square(
		&self,
		at: SquarePos,
	) -> bool {
		self.view.square(at).is_some()
	}

	/// C31 b: a square exists when it holds a tile or one of its eight neighbours on the same level does.
	pub(super) fn exists(
		&self,
		at: SquarePos,
	) -> bool {
		(-NEIGHBOUR_REACH..=NEIGHBOUR_REACH).any(|dx| {
			(-NEIGHBOUR_REACH..=NEIGHBOUR_REACH)
				.any(|dy| self.has_square(SquarePos::new(at.x + dx, at.y + dy, at.z)))
		})
	}

	/// The room of a square; none for a square that does not exist.
	pub(super) fn room(
		&self,
		at: SquarePos,
	) -> Option<&'a Room> {
		self.has_square(at).then(|| self.view.room_at(at)).flatten()
	}

	/// The sprites of a square's objects in list order (none for a square that does not exist).
	pub(super) fn sprites(
		&self,
		at: SquarePos,
	) -> Vec<SpriteId> {
		self.view
			.square(at)
			.map(|square| square.objects().map(|object| object.sprite()).collect())
			.unwrap_or_default()
	}

	/// The first object of the square that is a floor to stand on.
	pub(super) fn floor_sprite(
		&self,
		at: SquarePos,
	) -> Option<SpriteId> {
		self.sprites(at).into_iter().find(|&sprite| self.is_solid_floor_tile(sprite))
	}

	pub(super) fn is_solid_floor_tile(
		&self,
		sprite: SpriteId,
	) -> bool {
		self.definition(sprite).is_some_and(|tile| tile.has_flag(SOLID_FLOOR_FLAG))
	}

	/// The square holds a staircase tile.
	pub(super) fn has_stairs(
		&self,
		at: SquarePos,
	) -> bool {
		self.sprites(at).into_iter().any(|sprite| self.tiles().walk_facts(sprite).stairs.is_some())
	}

	/// The square is directly above a staircase tile.
	pub(super) fn stairs_below(
		&self,
		at: SquarePos,
	) -> bool {
		at.z > 0 && self.has_stairs(SquarePos::new(at.x, at.y, at.z - 1))
	}

	/// C31: a square is a solid floor when it holds a floor to stand on or a staircase.
	pub(super) fn is_solid_floor(
		&self,
		at: SquarePos,
	) -> bool {
		let sprites = self.sprites(at);
		!sprites.is_empty()
			&& (sprites.iter().any(|&sprite| self.is_solid_floor_tile(sprite))
				|| self.has_stairs(at))
	}
}
