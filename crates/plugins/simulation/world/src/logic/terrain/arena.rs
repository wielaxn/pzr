//! The chunk arena: the ordered object lists of all squares of one chunk, in one allocation of 12-byte elements
//! (`docs/design/world.md` section 3.2; the "arena, rooms from 4" layout of the entity-store spike).
//!
//! A square's list is a [`ListRange`] into the arena. A chunk is bulk loaded with every list sized exactly (most squares hold one
//! or two objects, so a room of four would waste most of the arena). A list that must grow moves to a room of the next size
//! class (4, 6, 9, 14, ... about 1.5 times each); the room it leaves goes to the free list of its size class, kept inside the
//! vacated elements themselves, so an edit does not allocate except when the arena itself runs out. The arena grows 64 elements
//! at a time and is trimmed after the bulk load.

use super::element::Element;

/// The room sizes lists grow through, in elements. Each is about 1.5 times the one before.
const ROOM_SIZES: [u16; 18] =
	[4, 6, 9, 14, 21, 32, 48, 72, 108, 162, 243, 365, 548, 822, 1233, 1850, 2775, 4163];
/// How many elements the arena asks for when it runs out of room.
const GROWTH_ELEMENTS: usize = 64;
/// End of a free list.
const NO_ROOM: u32 = u32::MAX;

/// Where one square's list sits in the arena: first element, how many objects, how many elements the room holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListRange {
	start: u32,
	len: u16,
	capacity: u16,
}

impl ListRange {
	/// The list of a square with no objects: it takes no room.
	pub const EMPTY: ListRange = ListRange {
		start: 0,
		len: 0,
		capacity: 0,
	};

	pub fn len(self) -> usize {
		usize::from(self.len)
	}

	pub fn is_empty(self) -> bool {
		self.len == 0
	}

	fn elements(self) -> std::ops::Range<usize> {
		let start = self.start as usize;
		start..start + usize::from(self.len)
	}
}

/// The object lists of one chunk.
#[derive(Debug, Clone, Default)]
pub struct ObjectArena {
	elements: Vec<Element>,
	/// First free room of each size class, or [`NO_ROOM`]. The next free room of a class is stored in the sprite field of the
	/// room's first element.
	free_rooms: Vec<u32>,
}

impl ObjectArena {
	pub fn new() -> ObjectArena {
		ObjectArena::default()
	}

	/// Puts a list at the end of the arena, sized exactly. The bulk load of a chunk uses this.
	pub fn store(
		&mut self,
		objects: &[Element],
	) -> ListRange {
		if objects.is_empty() {
			return ListRange::EMPTY;
		}
		let len = list_length(objects.len());
		self.reserve(objects.len());
		let start = self.elements.len() as u32;
		self.elements.extend_from_slice(objects);
		ListRange {
			start,
			len,
			capacity: len,
		}
	}

	/// The objects of a list, in list order.
	pub fn list(
		&self,
		range: ListRange,
	) -> &[Element] {
		&self.elements[range.elements()]
	}

	pub fn list_mut(
		&mut self,
		range: ListRange,
	) -> &mut [Element] {
		&mut self.elements[range.elements()]
	}

	/// Puts `element` at `index` of the list (`index` up to the list's length), moving the later ones along. Returns the list's
	/// new range; the list moves when its room is full.
	pub fn insert(
		&mut self,
		range: ListRange,
		index: usize,
		element: Element,
	) -> ListRange {
		assert!(index <= range.len(), "list index {index} past the end");
		let len = list_length(range.len() + 1);
		let mut range = self.with_room_for(range, len);
		let start = range.start as usize;
		self.elements.copy_within(start + index..start + range.len(), start + index + 1);
		self.elements[start + index] = element;
		range.len = len;
		range
	}

	/// Takes the object at `index` out of the list, closing the gap. The list stays in its room.
	pub fn remove(
		&mut self,
		range: ListRange,
		index: usize,
	) -> (ListRange, Element) {
		assert!(index < range.len(), "list index {index} out of range");
		let start = range.start as usize;
		let removed = self.elements[start + index];
		self.elements.copy_within(start + index + 1..start + range.len(), start + index);
		let range = ListRange {
			len: range.len - 1,
			..range
		};
		(range, removed)
	}

	/// Gives a list's room back, for another list to use.
	pub fn release(
		&mut self,
		range: ListRange,
	) {
		if range.capacity == 0 {
			return;
		}
		// A room smaller than the smallest class is not worth keeping; one between two classes keeps the smaller class's size.
		if let Some(class) = ROOM_SIZES.iter().rposition(|&size| size <= range.capacity) {
			self.push_free(class, range.start);
		}
	}

	/// Gives back the elements the bulk load asked for and did not use.
	pub fn trim(&mut self) {
		self.elements.shrink_to_fit();
	}

	/// The bytes the arena holds (its allocation, free rooms included).
	pub fn allocated_bytes(&self) -> usize {
		self.elements.capacity() * std::mem::size_of::<Element>()
	}

	/// How many elements the arena has handed out so far, free rooms included: it only grows when no free room fits.
	pub fn handed_out(&self) -> usize {
		self.elements.len()
	}

	/// `range` itself when its room holds `len` objects, else a bigger room with the same objects in it.
	fn with_room_for(
		&mut self,
		range: ListRange,
		len: u16,
	) -> ListRange {
		if len <= range.capacity {
			return range;
		}
		let capacity = room_capacity(len);
		let start = self.take_room(capacity);
		let from = range.start as usize;
		self.elements.copy_within(from..from + range.len(), start as usize);
		self.release(range);
		ListRange {
			start,
			len: range.len,
			capacity,
		}
	}

	/// A room of exactly `capacity` elements: a free one of that class, or new ones at the end of the arena.
	fn take_room(
		&mut self,
		capacity: u16,
	) -> u32 {
		if let Some(class) = ROOM_SIZES.iter().position(|&size| size == capacity)
			&& let Some(start) = self.pop_free(class)
		{
			return start;
		}
		self.reserve(usize::from(capacity));
		let start = self.elements.len() as u32;
		self.elements.resize(self.elements.len() + usize::from(capacity), Element::EMPTY);
		start
	}

	fn pop_free(
		&mut self,
		class: usize,
	) -> Option<u32> {
		let first = *self.free_rooms.get(class)?;
		if first == NO_ROOM {
			return None;
		}
		self.free_rooms[class] = self.elements[first as usize].sprite().0;
		Some(first)
	}

	fn push_free(
		&mut self,
		class: usize,
		start: u32,
	) {
		if self.free_rooms.len() <= class {
			self.free_rooms.resize(class + 1, NO_ROOM);
		}
		let next = self.free_rooms[class];
		self.elements[start as usize] = Element::EMPTY.with_sprite(crate::view::SpriteId(next));
		self.free_rooms[class] = start;
	}

	/// Makes sure `count` more elements fit without the vector doubling.
	fn reserve(
		&mut self,
		count: usize,
	) {
		let free = self.elements.capacity() - self.elements.len();
		if free < count {
			self.elements.reserve_exact(count.max(GROWTH_ELEMENTS));
		}
	}
}

/// A list length as the range stores it. A square cannot hold more objects than that.
fn list_length(count: usize) -> u16 {
	u16::try_from(count).expect("a square holds fewer than 65,536 objects")
}

/// The room a list of `len` objects moves to: the smallest size class that holds it (beyond the classes, exactly `len`).
fn room_capacity(len: u16) -> u16 {
	ROOM_SIZES.iter().copied().find(|&size| size >= len).unwrap_or(len)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::view::SpriteId;

	fn element(sprite: u32) -> Element {
		Element::EMPTY.with_sprite(SpriteId(sprite))
	}

	fn sprites(
		arena: &ObjectArena,
		range: ListRange,
	) -> Vec<u32> {
		arena.list(range).iter().map(|e| e.sprite().0).collect()
	}

	#[test]
	fn a_stored_list_reads_back_in_order_and_an_empty_one_takes_no_room() {
		let mut arena = ObjectArena::new();
		let range = arena.store(&[element(7), element(3), element(9)]);
		assert_eq!(sprites(&arena, range), [7, 3, 9]);
		assert_eq!(arena.store(&[]), ListRange::EMPTY);
		assert_eq!(arena.handed_out(), 3);
	}

	#[test]
	fn insert_keeps_the_order_and_a_full_list_moves_to_a_bigger_room() {
		let mut arena = ObjectArena::new();
		let mut range = arena.store(&[element(1), element(2)]);
		range = arena.insert(range, 1, element(10));
		range = arena.insert(range, 0, element(11));
		range = arena.insert(range, 4, element(12));
		assert_eq!(sprites(&arena, range), [11, 1, 10, 2, 12]);
		range = arena.insert(range, 5, element(13));
		assert_eq!(sprites(&arena, range), [11, 1, 10, 2, 12, 13]);
		let (range, removed) = arena.remove(range, 2);
		assert_eq!(removed.sprite(), SpriteId(10));
		assert_eq!(sprites(&arena, range), [11, 1, 2, 12, 13]);
	}

	#[test]
	fn a_room_that_was_left_is_used_again_by_the_next_list_that_needs_one_of_its_size() {
		let mut arena = ObjectArena::new();
		let mut first = ListRange::EMPTY;
		for sprite in 0..5 {
			first = arena.insert(first, first.len(), element(sprite));
		}
		// Growing from four to five left a room of four; the next list that outgrows nothing takes it.
		let before = arena.handed_out();
		let mut second = ListRange::EMPTY;
		for sprite in 100..104 {
			second = arena.insert(second, second.len(), element(sprite));
		}
		assert_eq!(arena.handed_out(), before);
		assert_eq!(sprites(&arena, second), [100, 101, 102, 103]);
		assert_eq!(sprites(&arena, first), [0, 1, 2, 3, 4]);
	}

	#[test]
	fn the_arena_asks_for_room_in_steps_of_sixty_four_elements() {
		let mut arena = ObjectArena::new();
		arena.store(&[element(1)]);
		assert_eq!(arena.allocated_bytes(), 64 * 12);
		arena.trim();
		assert_eq!(arena.allocated_bytes(), 12);
	}
}
