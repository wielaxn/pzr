//! Borrowed views of chunks, squares and objects: what a reader gets from [`WorldView`](super::WorldView).
//!
//! Nothing here owns data or copies sprite lists. Names come from the tile catalog when something must be printed or
//! drawn; lists are borrowed slices or concrete iterators. A hot loop fetches a [`ChunkRef`] once and reads its squares
//! without further virtual calls.

use std::collections::btree_map;
use std::ops::RangeInclusive;
use std::slice;

use crate::object_state::ObjectState;
use crate::objects::ObjectKind;
use crate::tiles::TileCatalog;
use pz_entities::hecs::Entity;

use super::area::{ChunkPos, Level, LocalPos, RoomId, SpriteId, SquarePos};
use crate::terrain::{
	Chunk, ChunkOrigin, Element, LevelSlab, ObjectFlags, SQUARES_PER_LEVEL, SquareFlags,
	square_index,
};

/// One chunk of the world, read-only.
#[derive(Clone, Copy)]
pub struct ChunkRef<'a> {
	chunk: &'a Chunk,
}

impl<'a> ChunkRef<'a> {
	pub(crate) fn new(chunk: &'a Chunk) -> ChunkRef<'a> {
		ChunkRef {
			chunk,
		}
	}

	pub fn pos(&self) -> ChunkPos {
		self.chunk.pos
	}

	/// The lowest and highest level that has a square (an empty range for a chunk with none).
	pub fn levels(&self) -> RangeInclusive<Level> {
		self.chunk.levels()
	}

	/// Rises on every edit of this chunk: the cache key for anything built from it.
	pub fn revision(&self) -> u32 {
		self.chunk.revision
	}

	/// Whether the chunk changed since it was last saved.
	pub fn is_dirty(&self) -> bool {
		self.chunk.dirty
	}

	pub fn origin(&self) -> ChunkOrigin {
		self.chunk.origin
	}

	/// The bytes the chunk holds in its tables (slabs, object arena, attached sprites, rooms), for memory reports.
	pub fn table_bytes(&self) -> usize {
		self.chunk.heap_bytes()
	}

	/// The square at a place in the chunk, `None` when it does not exist.
	pub fn square(
		&self,
		local: LocalPos,
		z: Level,
	) -> Option<SquareRef<'a>> {
		let slab = self.chunk.slab(z)?;
		let index = square_index(local);
		slab.exists_at(index)
			.then(|| SquareRef::new(local.in_chunk(self.chunk.pos, z), self.chunk, slab, index))
	}

	/// The squares that exist on one level, row by row (y outer, x inner).
	pub fn squares(
		&self,
		z: Level,
	) -> SquaresOnLevel<'a> {
		let slab = self.chunk.slab(z);
		SquaresOnLevel {
			chunk: self.chunk,
			z,
			slab,
			remaining: slab.map_or(0, LevelSlab::existing),
		}
	}

	/// Whether the column of the level 0 square at `local` is outdoors and open to the sky: in no room and with no floor above
	/// it (spec `spec/data/erosion.md` R11).
	pub fn sky_open(
		&self,
		local: LocalPos,
	) -> bool {
		self.chunk.sky_open_at(local)
	}
}

/// The squares of one level of a chunk.
pub struct SquaresOnLevel<'a> {
	chunk: &'a Chunk,
	z: Level,
	slab: Option<&'a LevelSlab>,
	/// The squares not yet given out, one bit each; the lowest bit is next.
	remaining: u64,
}

impl<'a> Iterator for SquaresOnLevel<'a> {
	type Item = SquareRef<'a>;

	fn next(&mut self) -> Option<SquareRef<'a>> {
		let slab = self.slab?;
		if self.remaining == 0 {
			return None;
		}
		let index = self.remaining.trailing_zeros() as usize;
		self.remaining &= self.remaining - 1;
		let local = local_of_index(index);
		Some(SquareRef::new(local.in_chunk(self.chunk.pos, self.z), self.chunk, slab, index))
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		let left = self.remaining.count_ones() as usize;
		(left, Some(left))
	}
}

/// The place in the chunk of the square with this slab index.
fn local_of_index(index: usize) -> LocalPos {
	debug_assert!(index < SQUARES_PER_LEVEL);
	LocalPos {
		x: (index % 8) as u8,
		y: (index / 8) as u8,
	}
}

/// The loaded chunks, in ascending chunk y, then chunk x.
pub struct ChunkIter<'a> {
	pub(crate) chunks: btree_map::Values<'a, (i32, i32), Chunk>,
}

impl<'a> Iterator for ChunkIter<'a> {
	type Item = ChunkRef<'a>;

	fn next(&mut self) -> Option<ChunkRef<'a>> {
		self.chunks.next().map(ChunkRef::new)
	}
}

/// One square, read-only.
#[derive(Clone, Copy)]
pub struct SquareRef<'a> {
	pos: SquarePos,
	chunk: &'a Chunk,
	slab: &'a LevelSlab,
	index: usize,
}

impl<'a> SquareRef<'a> {
	fn new(
		pos: SquarePos,
		chunk: &'a Chunk,
		slab: &'a LevelSlab,
		index: usize,
	) -> SquareRef<'a> {
		SquareRef {
			pos,
			chunk,
			slab,
			index,
		}
	}

	pub fn pos(&self) -> SquarePos {
		self.pos
	}

	/// The facts worked out from the objects, once, when the list was last made or changed.
	pub fn flags(&self) -> SquareFlags {
		self.slab.flags_at(self.index)
	}

	pub fn room(&self) -> Option<RoomId> {
		self.chunk.room_of_slot(self.slab.room_slot_at(self.index))
	}

	pub fn object_count(&self) -> usize {
		self.slab.range_at(self.index).len()
	}

	fn elements(&self) -> &'a [Element] {
		self.chunk.elements(self.slab.range_at(self.index))
	}

	/// The objects in list order. The order is behaviour (spec `spec/render/draw-order.md`).
	pub fn objects(&self) -> ObjectIter<'a> {
		ObjectIter {
			chunk: self.chunk,
			elements: self.elements().iter(),
		}
	}

	pub fn object(
		&self,
		index: usize,
	) -> Option<ObjectRef<'a>> {
		let element = *self.elements().get(index)?;
		Some(ObjectRef::new(self.chunk, element))
	}

	/// The objects of the square's special list, in list order (map-files O6).
	pub fn special_objects(&self) -> impl Iterator<Item = ObjectRef<'a>> + use<'a> {
		self.objects().filter(|object| object.flags().has(ObjectFlags::SPECIAL))
	}
}

/// The objects of a square in list order.
pub struct ObjectIter<'a> {
	chunk: &'a Chunk,
	elements: slice::Iter<'a, Element>,
}

impl<'a> Iterator for ObjectIter<'a> {
	type Item = ObjectRef<'a>;

	fn next(&mut self) -> Option<ObjectRef<'a>> {
		let element = *self.elements.next()?;
		Some(ObjectRef::new(self.chunk, element))
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.elements.size_hint()
	}
}

/// One object of a square, read-only.
#[derive(Clone, Copy)]
pub struct ObjectRef<'a> {
	chunk: &'a Chunk,
	element: Element,
}

impl<'a> ObjectRef<'a> {
	fn new(
		chunk: &'a Chunk,
		element: Element,
	) -> ObjectRef<'a> {
		ObjectRef {
			chunk,
			element,
		}
	}

	/// The sprite the object shows.
	pub fn sprite(&self) -> SpriteId {
		self.element.sprite()
	}

	pub fn kind(&self) -> ObjectKind {
		self.element.kind()
	}

	/// The sprites attached to the object, in attach order.
	pub fn attached(&self) -> &'a [SpriteId] {
		self.chunk.attached_sprites(self.element)
	}

	pub fn flags(&self) -> ObjectFlags {
		self.element.flags()
	}

	/// The entity of the object, once it has been promoted.
	pub fn entity(&self) -> Option<Entity> {
		self.chunk.entity_of(self.element)
	}

	/// The state the chunk keeps for the object, once it has been promoted and its state set.
	pub fn kept_state(&self) -> Option<ObjectState> {
		self.chunk.state_of(self.element)
	}

	/// The state of the object: the kept one, else that of an untouched object of its kind and picture.
	pub fn state(
		&self,
		tiles: &TileCatalog,
	) -> ObjectState {
		self.kept_state()
			.unwrap_or_else(|| ObjectState::initial_of(tiles, self.kind(), self.sprite()))
	}
}
