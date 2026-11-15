//! A chunk: the squares of an 8 by 8 block of the world on every level that has squares.
//!
//! Storage is the chunk arena of `docs/design/world.md` section 3.2: one [`LevelSlab`] per level (square flags, room slot and
//! list range per square), one [`ObjectArena`] holding every square's object list, and one table of attached sprites.

use std::ops::RangeInclusive;

use pz_data_maps::grid::CHUNK_SQUARES;

use super::arena::{ListRange, ObjectArena};
use super::element::{AttachedRun, Element};
use super::flags::SquareFlags;
use super::objects::ObjectData;
use super::promotion::PromotedTable;
use super::saved_floor_items::SavedFloorItem;
use super::slab::{LevelSlab, NO_ROOM_SLOT, square_index};
use crate::tiles::TileCatalog;
use crate::view::{ChunkPos, Level, LocalPos, RoomId, SpriteId};

/// Where the chunk's content came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChunkOrigin {
	/// Made from the map files (and stamps and erosion) when first needed.
	Created,
	/// Read from a save.
	FromSave,
}

/// The lowest level above the ground.
pub(super) const FIRST_LEVEL_ABOVE_GROUND: Level = 1;

/// The bit of a column in the column masks.
pub fn column_bit(local: LocalPos) -> u32 {
	u32::from(local.y) * CHUNK_SQUARES as u32 + u32::from(local.x)
}

/// The squares of one chunk.
#[derive(Debug, Clone)]
pub struct Chunk {
	pub(crate) pos: ChunkPos,
	pub(crate) origin: ChunkOrigin,
	pub(crate) revision: u32,
	/// Changed since the last save (an edit sets it; the save layer clears it).
	pub(crate) dirty: bool,
	/// The level of the first slab; the slabs run up from it with no gap.
	lowest_level: Level,
	slabs: Vec<LevelSlab>,
	pub(super) arena: ObjectArena,
	/// Attached sprites of all objects, one run per object, appended and never moved.
	attached: Vec<SpriteId>,
	/// The rooms the chunk's squares are in; a square's room slot is the place here plus one.
	rooms: Vec<RoomId>,
	/// Objects tied to entities.
	pub(super) promoted: PromotedTable,
	/// One bit per level 0 column, `y * 8 + x`: in no room, as the map says (erosion.md R11).
	outdoors: u64,
	/// One bit per column: some square above ground level in it has a solid floor.
	floor_above: u64,
	/// The world items a saved chunk had, until the item store takes them.
	saved_floor_items: Vec<SavedFloorItem>,
}

impl Chunk {
	/// A chunk with no squares.
	pub fn new(
		pos: ChunkPos,
		origin: ChunkOrigin,
	) -> Chunk {
		Chunk {
			pos,
			origin,
			revision: 0,
			dirty: false,
			lowest_level: 0,
			slabs: Vec::new(),
			arena: ObjectArena::new(),
			attached: Vec::new(),
			rooms: Vec::new(),
			promoted: PromotedTable::default(),
			outdoors: u64::MAX,
			floor_above: 0,
			saved_floor_items: Vec::new(),
		}
	}

	/// The world items the saved chunk had, in file order; empty for a chunk made from the map files.
	pub fn saved_floor_items(&self) -> &[SavedFloorItem] {
		&self.saved_floor_items
	}

	/// Notes a world item the saved chunk had, whose picture-less object is already in its square's list.
	pub fn keep_saved_floor_item(
		&mut self,
		item: SavedFloorItem,
	) {
		self.saved_floor_items.push(item);
	}

	/// Sets which columns are outdoors, that is in no room; bit `y * 8 + x`. A column is also open to the sky when no square
	/// above ground level has a floor in it, which the chunk keeps up to date itself.
	pub fn set_outdoor_columns(
		&mut self,
		mask: u64,
	) {
		self.outdoors = mask;
	}

	/// Whether the column is outdoors and open to the sky: in no room and with no floor above ground level (erosion.md R11).
	pub fn sky_open_at(
		&self,
		local: LocalPos,
	) -> bool {
		let bit = 1u64 << column_bit(local);
		self.outdoors & !self.floor_above & bit != 0
	}

	/// Works out again whether a square above ground level has a solid floor in the column. Call it after the list of any
	/// square at level 1 or above changed.
	pub(super) fn refresh_column_floor(
		&mut self,
		local: LocalPos,
	) {
		let index = square_index(local);
		let has_floor = self.levels().filter(|&z| z >= FIRST_LEVEL_ABOVE_GROUND).any(|z| {
			self.slab(z).is_some_and(|slab| {
				slab.exists_at(index) && slab.flags_at(index).has(SquareFlags::SOLID_FLOOR)
			})
		});
		let bit = 1u64 << column_bit(local);
		if has_floor {
			self.floor_above |= bit;
		} else {
			self.floor_above &= !bit;
		}
	}

	/// Whether the world may drop the chunk: nothing in it is unsaved and no entity depends on it.
	pub fn can_be_released(&self) -> bool {
		!self.dirty && self.promoted.live_count() == 0
	}

	/// Notes an edit: the revision rises and the chunk is dirty.
	pub(crate) fn mark_edited(&mut self) {
		self.revision += 1;
		self.dirty = true;
	}

	/// Makes the square exist at `local` on level `z` with these objects in this order and this room, working out its flags.
	/// A square already there is replaced. This is how a chunk is built; it does not count as an edit.
	pub fn insert_square(
		&mut self,
		local: LocalPos,
		z: Level,
		room: Option<RoomId>,
		objects: &[ObjectData],
		tiles: &TileCatalog,
	) {
		let room_slot = room.map_or(NO_ROOM_SLOT, |room| self.room_slot_of(room));
		let elements: Vec<Element> =
			objects.iter().map(|object| self.pack_object(object)).collect();
		let flags = flags_of(&elements, tiles);
		let index = square_index(local);
		let old =
			self.slab(z).filter(|slab| slab.exists_at(index)).map(|slab| slab.range_at(index));
		if let Some(old) = old {
			self.arena.release(old);
		}
		let range = self.arena.store(&elements);
		self.slab_for_insert(z).set(index, flags, room_slot, range);
		if z >= FIRST_LEVEL_ABOVE_GROUND {
			self.refresh_column_floor(local);
		}
	}

	/// Gives an existing square another room, or none. False when the square does not exist.
	pub fn set_room(
		&mut self,
		local: LocalPos,
		z: Level,
		room: Option<RoomId>,
	) -> bool {
		if !self.square_exists(local, z) {
			return false;
		}
		let slot = room.map_or(NO_ROOM_SLOT, |room| self.room_slot_of(room));
		if let Some(slab) = self.slab_mut(z) {
			slab.set_room_slot(square_index(local), slot);
		}
		true
	}

	/// Gives back the room the bulk load asked for and did not use. Call it once a chunk is built.
	pub fn finish_loading(&mut self) {
		self.slabs.shrink_to_fit();
		self.arena.trim();
		self.attached.shrink_to_fit();
		self.rooms.shrink_to_fit();
	}

	pub fn square_exists(
		&self,
		local: LocalPos,
		z: Level,
	) -> bool {
		self.slab(z).is_some_and(|slab| slab.exists_at(square_index(local)))
	}

	/// The lowest and highest level that has a square (an empty range for an empty chunk).
	pub fn levels(&self) -> RangeInclusive<Level> {
		if self.slabs.is_empty() {
			// An empty range on purpose: no level has a square.
			#[allow(clippy::reversed_empty_ranges)]
			return 0..=-1;
		}
		self.lowest_level..=self.lowest_level + self.slabs.len() as Level - 1
	}

	/// The squares of one level, `None` when the chunk has no slab there.
	pub fn slab(
		&self,
		z: Level,
	) -> Option<&LevelSlab> {
		let place = usize::try_from(z.checked_sub(self.lowest_level)?).ok()?;
		self.slabs.get(place)
	}

	pub(super) fn slab_mut(
		&mut self,
		z: Level,
	) -> Option<&mut LevelSlab> {
		let place = usize::try_from(z.checked_sub(self.lowest_level)?).ok()?;
		self.slabs.get_mut(place)
	}

	/// The objects stored for a list range, packed.
	pub fn elements(
		&self,
		range: ListRange,
	) -> &[Element] {
		self.arena.list(range)
	}

	/// The sprites attached to an object, in attach order.
	pub fn attached_sprites(
		&self,
		element: Element,
	) -> &[SpriteId] {
		match self.attached_run_of(element) {
			Some(run) => {
				let start = run.start as usize;
				&self.attached[start..start + usize::from(run.len)]
			}
			None => &[],
		}
	}

	/// Where the attached sprites of an object are: in its element, or in its promoted record once it has an entity.
	pub(super) fn attached_run_of(
		&self,
		element: Element,
	) -> Option<AttachedRun> {
		match element.entity_place() {
			Some(place) => self.promoted.attached_of(place),
			None => element.attached_run(),
		}
	}

	/// The room of a room slot, `None` for the no-room slot.
	pub fn room_of_slot(
		&self,
		slot: u16,
	) -> Option<RoomId> {
		let place = usize::from(slot).checked_sub(1)?;
		self.rooms.get(place).copied()
	}

	/// The objects of a square as owned values, in list order; `None` when the square does not exist.
	pub fn objects_at(
		&self,
		local: LocalPos,
		z: Level,
	) -> Option<Vec<ObjectData>> {
		let slab = self.slab(z)?;
		let index = square_index(local);
		if !slab.exists_at(index) {
			return None;
		}
		Some(
			self.elements(slab.range_at(index))
				.iter()
				.map(|&element| self.unpack_object(element))
				.collect(),
		)
	}

	/// How many squares exist, over all levels.
	pub fn square_count(&self) -> usize {
		self.slabs.iter().map(|slab| slab.existing().count_ones() as usize).sum()
	}

	/// Bytes the chunk holds in its tables: the slabs, the arena, the attached sprites and the room list.
	pub fn heap_bytes(&self) -> usize {
		self.slabs.capacity() * std::mem::size_of::<LevelSlab>()
			+ self.arena.allocated_bytes()
			+ self.attached.capacity() * std::mem::size_of::<SpriteId>()
			+ self.rooms.capacity() * std::mem::size_of::<RoomId>()
	}

	pub(super) fn pack_object(
		&mut self,
		object: &ObjectData,
	) -> Element {
		let run = self.store_attached(&object.attached);
		Element::of_object(object, run)
	}

	pub(crate) fn unpack_object(
		&self,
		element: Element,
	) -> ObjectData {
		ObjectData {
			sprite: element.sprite(),
			kind: element.kind(),
			flags: element.flags(),
			attached: self.attached_sprites(element).into(),
		}
	}

	pub(super) fn store_attached(
		&mut self,
		sprites: &[SpriteId],
	) -> Option<AttachedRun> {
		if sprites.is_empty() {
			return None;
		}
		let start = u32::try_from(self.attached.len())
			.expect("a chunk holds fewer attached sprites than u32 counts");
		let len =
			u16::try_from(sprites.len()).expect("an object has fewer than 65,536 attached sprites");
		self.attached.extend_from_slice(sprites);
		Some(AttachedRun {
			start,
			len,
		})
	}

	/// The run of `run` with `sprite` at its end. The run grows in place when it is the last in the table; otherwise it is copied
	/// to the end (the old one stays where it was: the table only grows). `None` when the run is full.
	pub(super) fn extended_run(
		&mut self,
		run: Option<AttachedRun>,
		sprite: SpriteId,
	) -> Option<AttachedRun> {
		let Some(run) = run else {
			return self.store_attached(&[sprite]);
		};
		let len = run.len.checked_add(1)?;
		let start = run.start as usize;
		if start + usize::from(run.len) == self.attached.len() {
			self.attached.push(sprite);
			return Some(AttachedRun {
				len,
				..run
			});
		}
		let mut sprites = self.attached[start..start + usize::from(run.len)].to_vec();
		sprites.push(sprite);
		self.store_attached(&sprites)
	}

	/// The slot of a room in the chunk's room table, adding the room when it is new.
	fn room_slot_of(
		&mut self,
		room: RoomId,
	) -> u16 {
		let place = match self.rooms.iter().position(|&known| known == room) {
			Some(place) => place,
			None => {
				self.rooms.push(room);
				self.rooms.len() - 1
			}
		};
		u16::try_from(place + 1).expect("a chunk is in fewer than 65,535 rooms")
	}

	/// The slab of level `z`, adding it (and any slab between it and the others) when the chunk has none there yet.
	fn slab_for_insert(
		&mut self,
		z: Level,
	) -> &mut LevelSlab {
		if self.slabs.is_empty() {
			self.lowest_level = z;
		}
		while z < self.lowest_level {
			self.slabs.insert(0, LevelSlab::new());
			self.lowest_level -= 1;
		}
		let place = (z - self.lowest_level) as usize;
		if place >= self.slabs.len() {
			self.slabs.resize_with(place + 1, LevelSlab::new);
		}
		&mut self.slabs[place]
	}
}

/// The flags of a square: the facts of its objects' sprites combined (any object having a fact is enough) and the kinds
/// present.
pub(super) fn flags_of(
	elements: &[Element],
	tiles: &TileCatalog,
) -> SquareFlags {
	SquareFlags::of_objects(
		elements.iter().map(|element| (tiles.facts(element.sprite()), element.kind())),
	)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::fake::flat_catalog;
	use crate::objects::ObjectKind;
	use crate::view::SpriteId;

	fn at(
		x: u8,
		y: u8,
	) -> LocalPos {
		LocalPos::new(x, y).expect("inside the chunk")
	}

	fn plain(sprite: u32) -> ObjectData {
		ObjectData {
			sprite: SpriteId(sprite),
			kind: ObjectKind::Plain,
			flags: super::super::objects::ObjectFlags::NONE,
			attached: Box::default(),
		}
	}

	#[test]
	fn squares_come_back_row_by_row_per_level_and_levels_span_the_squares() {
		let tiles = flat_catalog(&[]);
		let mut chunk = Chunk::new((3, 4), ChunkOrigin::Created);
		assert_eq!(chunk.levels().count(), 0);
		for (x, y, z) in [(5, 1, 0), (2, 1, 0), (7, 0, 0), (0, 0, -1), (0, 0, 2)] {
			chunk.insert_square(at(x, y), z, None, &[], &tiles);
		}
		let ground: Vec<u32> = (0..64)
			.filter(|&i| chunk.slab(0).is_some_and(|slab| slab.exists_at(i)))
			.map(|i| i as u32)
			.collect();
		assert_eq!(ground, [7, 10, 13], "squares (7,0), (2,1), (5,1) in index order");
		assert_eq!(chunk.levels(), -1..=2);
		assert!(chunk.square_exists(at(2, 1), 0) && !chunk.square_exists(at(2, 1), 1));
		assert_eq!(chunk.square_count(), 5);
	}

	#[test]
	fn a_square_put_again_replaces_the_old_one_and_a_room_keeps_its_slot() {
		let tiles = flat_catalog(&[]);
		let mut chunk = Chunk::new((0, 0), ChunkOrigin::Created);
		chunk.insert_square(at(1, 1), 0, Some(RoomId(77)), &[plain(1), plain(2)], &tiles);
		chunk.insert_square(at(2, 1), 0, Some(RoomId(77)), &[plain(3)], &tiles);
		chunk.insert_square(at(1, 1), 0, None, &[plain(9)], &tiles);
		let sprites = |x| {
			chunk
				.objects_at(at(x, 1), 0)
				.map(|objects| objects.iter().map(|o| o.sprite.0).collect::<Vec<_>>())
		};
		assert_eq!(sprites(1), Some(vec![9]));
		assert_eq!(sprites(2), Some(vec![3]));
		assert_eq!(sprites(3), None);
		let slot = |x| chunk.slab(0).map(|slab| slab.room_slot_at(square_index(at(x, 1))));
		assert_eq!(slot(1), Some(NO_ROOM_SLOT));
		assert_eq!(chunk.room_of_slot(slot(2).unwrap_or(0)), Some(RoomId(77)));
	}

	#[test]
	fn the_sky_open_mask_has_one_bit_per_column_row_by_row() {
		let mut chunk = Chunk::new((0, 0), ChunkOrigin::Created);
		assert!(chunk.sky_open_at(at(3, 3)));
		chunk.set_outdoor_columns(1 << (2 * 8 + 5));
		assert!(chunk.sky_open_at(at(5, 2)));
		assert!(!chunk.sky_open_at(at(2, 5)) && !chunk.sky_open_at(at(0, 0)));
	}
}
