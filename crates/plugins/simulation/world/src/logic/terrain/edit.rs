//! Changing the object list of a square: each edit keeps the list order of the others, works the square's flags out again from
//! the new list, keeps the column's sky-open fact right, makes the chunk dirty and raises its revision (the cache key for
//! anything built from the chunk).
//!
//! These are the chunk's own operations. The world-level editor (`crate::edit::WorldEditor`) calls them and adds the world
//! revision and the change log.

use super::arena::ListRange;
use super::chunk::{Chunk, FIRST_LEVEL_ABOVE_GROUND, flags_of};
use super::element::Element;
use super::objects::ObjectData;
use super::slab::square_index;
use crate::tiles::TileCatalog;
use crate::view::{Level, LocalPos, SpriteId};
use pz_data_maps::grid::{HIGHEST_LEVEL, LOWEST_LEVEL};

impl Chunk {
	/// Puts an object at `index` of the square's list (`index` up to the number of objects: the end). False when the square does
	/// not exist or the index is past the end.
	pub fn insert_object(
		&mut self,
		local: LocalPos,
		z: Level,
		index: usize,
		object: &ObjectData,
		tiles: &TileCatalog,
	) -> bool {
		let Some(range) = self.range_of(local, z).filter(|range| index <= range.len()) else {
			return false;
		};
		let element = self.pack_object(object);
		let range = self.arena.insert(range, index, element);
		self.changed(local, z, range, tiles);
		true
	}

	/// Takes the object at `index` out of the square's list and returns it. `None` when there is no such object.
	pub fn remove_object(
		&mut self,
		local: LocalPos,
		z: Level,
		index: usize,
		tiles: &TileCatalog,
	) -> Option<ObjectData> {
		let range = self.range_of(local, z).filter(|range| index < range.len())?;
		let (range, element) = self.arena.remove(range, index);
		let removed = self.unpack_object(element);
		self.promoted.release(element);
		self.changed(local, z, range, tiles);
		Some(removed)
	}

	/// Shows another sprite on the object at `index`; the object keeps its kind, flags and attached sprites. False when there is no
	/// such object.
	pub fn set_object_sprite(
		&mut self,
		local: LocalPos,
		z: Level,
		index: usize,
		sprite: SpriteId,
		tiles: &TileCatalog,
	) -> bool {
		let Some(range) = self.range_of(local, z).filter(|range| index < range.len()) else {
			return false;
		};
		let element: &mut Element = &mut self.arena.list_mut(range)[index];
		*element = element.with_sprite(sprite);
		self.changed(local, z, range, tiles);
		true
	}

	/// Adds sprite `sprite` to the sprites attached to the object at `index`. False when there is no such object or it already
	/// has as many attached sprites as a run can count.
	pub fn attach_sprite(
		&mut self,
		local: LocalPos,
		z: Level,
		index: usize,
		sprite: SpriteId,
		tiles: &TileCatalog,
	) -> bool {
		let Some(range) = self.range_of(local, z).filter(|range| index < range.len()) else {
			return false;
		};
		let element = self.arena.list(range)[index];
		let Some(run) = self.extended_run(self.attached_run_of(element), sprite) else {
			return false;
		};
		match element.entity_place() {
			Some(place) => self.promoted.set_attached(place, Some(run)),
			None => self.arena.list_mut(range)[index] = element.with_attached(Some(run)),
		}
		self.changed(local, z, range, tiles);
		true
	}

	/// Makes a square exist with no objects. False when it already exists or the level is outside the chunk's levels.
	pub fn add_square(
		&mut self,
		local: LocalPos,
		z: Level,
		tiles: &TileCatalog,
	) -> bool {
		if !(LOWEST_LEVEL..=HIGHEST_LEVEL).contains(&z) || self.square_exists(local, z) {
			return false;
		}
		self.insert_square(local, z, None, &[], tiles);
		self.mark_edited();
		true
	}

	/// How many objects the square holds, `None` when it does not exist.
	pub fn object_count(
		&self,
		local: LocalPos,
		z: Level,
	) -> Option<usize> {
		self.range_of(local, z).map(ListRange::len)
	}

	/// The object at `index` of a square, packed.
	pub fn element_at(
		&self,
		local: LocalPos,
		z: Level,
		index: usize,
	) -> Option<Element> {
		let range = self.range_of(local, z)?;
		self.arena.list(range).get(index).copied()
	}

	pub(super) fn range_of(
		&self,
		local: LocalPos,
		z: Level,
	) -> Option<ListRange> {
		let slab = self.slab(z)?;
		let index = square_index(local);
		slab.exists_at(index).then(|| slab.range_at(index))
	}

	/// Records a new list range for a square, works its flags and its column's sky-open fact out again, and notes the edit.
	fn changed(
		&mut self,
		local: LocalPos,
		z: Level,
		range: ListRange,
		tiles: &TileCatalog,
	) {
		let flags = flags_of(self.arena.list(range), tiles);
		let index = square_index(local);
		if let Some(slab) = self.slab_mut(z) {
			slab.set_range(index, range);
			slab.set_flags(index, flags);
		}
		if z >= FIRST_LEVEL_ABOVE_GROUND {
			self.refresh_column_floor(local);
		}
		self.mark_edited();
	}
}
