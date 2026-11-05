//! The four ways of holding the ordered object list of every square that the edit-rate benchmark compares, behind one
//! small trait. Every list element is a 12-byte [`Object`]: either a packed record (sprite, flags, a few bytes of
//! inert state) or the id of an entity, told apart by a flag bit. All data is invented.

use smallvec::SmallVec;

/// Squares in one chunk; square numbers are chunk-major, so `square / SQUARES_PER_CHUNK` is the chunk.
pub const SQUARES_PER_CHUNK: usize = 64;
const CHUNK_SHIFT: usize = 6;

/// Flag bit that marks an element as an entity id instead of a packed record.
const ENTITY_FLAG: u16 = 0x8000;
/// Bytes of inert state in a packed record (health, material, owner id and spare room).
const STATE_BYTES: usize = 6;

/// One element of a square's list. 12 bytes: sprite id 4, flags 2, inert state 6.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Object {
	pub sprite: u32,
	pub flags: u16,
	pub state: [u8; STATE_BYTES],
}

impl Object {
	pub const EMPTY: Object = Object {
		sprite: 0,
		flags: 0,
		state: [0; STATE_BYTES],
	};

	/// A packed record. `flags` loses its top bit, which is reserved for entity references.
	pub fn packed(sprite: u32, flags: u16, state: [u8; STATE_BYTES]) -> Object {
		Object {
			sprite,
			flags: flags & !ENTITY_FLAG,
			state,
		}
	}

	/// A reference to an entity, given its raw 64-bit id: low half in `sprite`, high half in the state bytes.
	pub fn entity(raw_id: u64) -> Object {
		let high = ((raw_id >> 32) as u32).to_le_bytes();
		Object {
			sprite: raw_id as u32,
			flags: ENTITY_FLAG,
			state: [high[0], high[1], high[2], high[3], 0, 0],
		}
	}

	pub fn is_entity(&self) -> bool {
		self.flags & ENTITY_FLAG != 0
	}

	/// The raw entity id, for an entity reference.
	pub fn entity_raw(&self) -> u64 {
		let high = u32::from_le_bytes([self.state[0], self.state[1], self.state[2], self.state[3]]);
		(u64::from(high) << 32) | u64::from(self.sprite)
	}
}

/// The chunk a square belongs to.
pub fn chunk_of(square: usize) -> usize {
	square >> CHUNK_SHIFT
}

/// One way to hold the ordered object list of every square.
pub trait SquareLayout {
	/// Short name for the report.
	const NAME: &'static str;

	/// An empty store for `squares` squares (a whole number of chunks).
	fn new(squares: usize) -> Self;
	/// Sets the whole list of a square that is still empty (a chunk load or a build).
	fn fill_square(&mut self, square: usize, objects: &[Object]);
	/// Called once after the bulk load; may trim spare room.
	fn finish_build(&mut self) {}
	fn objects(&self, square: usize) -> &[Object];
	fn push(&mut self, square: usize, object: Object);
	fn insert(&mut self, square: usize, index: usize, object: Object);
	fn remove(&mut self, square: usize, index: usize) -> Object;
	fn replace(&mut self, square: usize, index: usize, object: Object);
}

// ---------------------------------------------------------------------------------------------------------------
// (a) one Vec per square

pub struct VecPerSquare {
	lists: Vec<Vec<Object>>,
}

impl SquareLayout for VecPerSquare {
	const NAME: &'static str = "Vec per square";

	fn new(squares: usize) -> Self {
		VecPerSquare {
			lists: vec![Vec::new(); squares],
		}
	}

	fn fill_square(&mut self, square: usize, objects: &[Object]) {
		self.lists[square].extend_from_slice(objects);
	}

	fn objects(&self, square: usize) -> &[Object] {
		&self.lists[square]
	}

	fn push(&mut self, square: usize, object: Object) {
		self.lists[square].push(object);
	}

	fn insert(&mut self, square: usize, index: usize, object: Object) {
		self.lists[square].insert(index, object);
	}

	fn remove(&mut self, square: usize, index: usize) -> Object {
		self.lists[square].remove(index)
	}

	fn replace(&mut self, square: usize, index: usize, object: Object) {
		self.lists[square][index] = object;
	}
}

// ---------------------------------------------------------------------------------------------------------------
// (b) inline array of four that spills to the heap: hand-written, then the smallvec crate

const INLINE_CAPACITY: usize = 4;
/// Capacity given to the heap list when a square outgrows the inline array.
const SPILL_CAPACITY: usize = 8;

enum InlineList {
	Inline {
		len: u8,
		items: [Object; INLINE_CAPACITY],
	},
	Spilled(Vec<Object>),
}

impl InlineList {
	fn empty() -> InlineList {
		InlineList::Inline {
			len: 0,
			items: [Object::EMPTY; INLINE_CAPACITY],
		}
	}

	fn as_slice(&self) -> &[Object] {
		match self {
			InlineList::Inline { len, items } => &items[..usize::from(*len)],
			InlineList::Spilled(list) => list,
		}
	}

	fn insert(&mut self, index: usize, object: Object) {
		match self {
			InlineList::Inline { len, items } if usize::from(*len) < INLINE_CAPACITY => {
				let used = usize::from(*len);
				items.copy_within(index..used, index + 1);
				items[index] = object;
				*len += 1;
			}
			InlineList::Inline { len, items } => {
				let mut list = Vec::with_capacity(SPILL_CAPACITY);
				list.extend_from_slice(&items[..usize::from(*len)]);
				list.insert(index, object);
				*self = InlineList::Spilled(list);
			}
			InlineList::Spilled(list) => list.insert(index, object),
		}
	}

	fn remove(&mut self, index: usize) -> Object {
		match self {
			InlineList::Inline { len, items } => {
				let used = usize::from(*len);
				let removed = items[index];
				items.copy_within(index + 1..used, index);
				*len -= 1;
				removed
			}
			InlineList::Spilled(list) => list.remove(index),
		}
	}

	fn replace(&mut self, index: usize, object: Object) {
		match self {
			InlineList::Inline { items, .. } => items[index] = object,
			InlineList::Spilled(list) => list[index] = object,
		}
	}

	fn fill(&mut self, objects: &[Object]) {
		if objects.len() <= INLINE_CAPACITY {
			let mut items = [Object::EMPTY; INLINE_CAPACITY];
			items[..objects.len()].copy_from_slice(objects);
			*self = InlineList::Inline {
				len: objects.len() as u8,
				items,
			};
		} else {
			let mut list = Vec::with_capacity(SPILL_CAPACITY.max(objects.len()));
			list.extend_from_slice(objects);
			*self = InlineList::Spilled(list);
		}
	}
}

/// Hand-written, safe: an inline array of four, or a `Vec` once a square holds more.
pub struct InlineFour {
	lists: Vec<InlineList>,
}

impl SquareLayout for InlineFour {
	const NAME: &'static str = "inline 4, hand-written";

	fn new(squares: usize) -> Self {
		InlineFour {
			lists: (0..squares).map(|_| InlineList::empty()).collect(),
		}
	}

	fn fill_square(&mut self, square: usize, objects: &[Object]) {
		self.lists[square].fill(objects);
	}

	fn objects(&self, square: usize) -> &[Object] {
		self.lists[square].as_slice()
	}

	fn push(&mut self, square: usize, object: Object) {
		let end = self.lists[square].as_slice().len();
		self.lists[square].insert(end, object);
	}

	fn insert(&mut self, square: usize, index: usize, object: Object) {
		self.lists[square].insert(index, object);
	}

	fn remove(&mut self, square: usize, index: usize) -> Object {
		self.lists[square].remove(index)
	}

	fn replace(&mut self, square: usize, index: usize, object: Object) {
		self.lists[square].replace(index, object);
	}
}

/// The same idea with the `smallvec` crate (dev-dependency of this benchmark only).
pub struct SmallVecFour {
	lists: Vec<SmallVec<[Object; INLINE_CAPACITY]>>,
}

impl SquareLayout for SmallVecFour {
	const NAME: &'static str = "inline 4, smallvec";

	fn new(squares: usize) -> Self {
		SmallVecFour {
			lists: vec![SmallVec::new(); squares],
		}
	}

	fn fill_square(&mut self, square: usize, objects: &[Object]) {
		self.lists[square].extend_from_slice(objects);
	}

	fn objects(&self, square: usize) -> &[Object] {
		&self.lists[square]
	}

	fn push(&mut self, square: usize, object: Object) {
		self.lists[square].push(object);
	}

	fn insert(&mut self, square: usize, index: usize, object: Object) {
		self.lists[square].insert(index, object);
	}

	fn remove(&mut self, square: usize, index: usize) -> Object {
		self.lists[square].remove(index)
	}

	fn replace(&mut self, square: usize, index: usize, object: Object) {
		self.lists[square][index] = object;
	}
}

// ---------------------------------------------------------------------------------------------------------------
// (c) one arena per chunk, per-square ranges, free lists by size class

/// Room sizes a square's range can have. A list that outgrows its room moves to the next size. An arena type picks
/// where in this table its sizes start: 0 gives tight rooms of 2, 3, 4, ...; 2 gives rooms of 4 and up.
const ALL_ROOM_SIZES: [u16; 15] = [2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256];
const NO_ROOM: u8 = u8::MAX;
const END_OF_FREE_LIST: u32 = u32::MAX;
/// Spare slots left at the end of a chunk's arena after a bulk load.
const ARENA_HEADROOM_SLOTS: usize = 16;
/// Slots added at a time when a chunk's arena has to grow.
const ARENA_GROWTH_SLOTS: usize = 64;

#[derive(Clone, Copy)]
struct SquareRange {
	start: u32,
	len: u16,
	/// Index into the arena's room sizes, or `NO_ROOM` for a square that never held an object.
	room: u8,
}

struct ChunkArena<const FIRST: usize> {
	slots: Vec<Object>,
	ranges: [SquareRange; SQUARES_PER_CHUNK],
	/// First free range of each room size; a free range keeps the next one's start in its first slot.
	free_heads: [u32; ALL_ROOM_SIZES.len()],
}

fn room_size<const FIRST: usize>(room: u8) -> usize {
	usize::from(ALL_ROOM_SIZES[FIRST + usize::from(room)])
}

fn smallest_room_for<const FIRST: usize>(len: usize) -> u8 {
	let room = ALL_ROOM_SIZES[FIRST..]
		.iter()
		.position(|&size| usize::from(size) >= len)
		.expect("a square never holds more objects than the largest room");
	room as u8
}

impl<const FIRST: usize> ChunkArena<FIRST> {
	fn new() -> Self {
		ChunkArena {
			slots: Vec::new(),
			ranges: [SquareRange {
				start: 0,
				len: 0,
				room: NO_ROOM,
			}; SQUARES_PER_CHUNK],
			free_heads: [END_OF_FREE_LIST; ALL_ROOM_SIZES.len()],
		}
	}

	fn room_of(range: SquareRange) -> usize {
		match range.room {
			NO_ROOM => 0,
			room => room_size::<FIRST>(room),
		}
	}

	/// A range of the room's size in slots: from the free list of that size, else from the end of the arena.
	fn take_range(&mut self, room: u8) -> u32 {
		let head = self.free_heads[usize::from(room)];
		if head != END_OF_FREE_LIST {
			self.free_heads[usize::from(room)] = self.slots[head as usize].sprite;
			return head;
		}
		let size = room_size::<FIRST>(room);
		let start = self.slots.len();
		if self.slots.capacity() < start + size {
			self.slots.reserve_exact(size.max(ARENA_GROWTH_SLOTS));
		}
		self.slots.resize(start + size, Object::EMPTY);
		start as u32
	}

	fn give_back_range(&mut self, start: u32, room: u8) {
		self.slots[start as usize].sprite = self.free_heads[usize::from(room)];
		self.free_heads[usize::from(room)] = start;
	}

	/// Makes sure the square has room for one more object, moving its range to the next size if it is full.
	fn make_room(&mut self, local: usize) {
		let range = self.ranges[local];
		let len = usize::from(range.len);
		if len < Self::room_of(range) {
			return;
		}
		let bigger = if range.room == NO_ROOM {
			0
		} else {
			range.room + 1
		};
		let start = self.take_range(bigger);
		if range.room != NO_ROOM {
			let old = range.start as usize;
			self.slots.copy_within(old..old + len, start as usize);
			self.give_back_range(range.start, range.room);
		}
		self.ranges[local].start = start;
		self.ranges[local].room = bigger;
	}

	fn list(&self, local: usize) -> &[Object] {
		let range = self.ranges[local];
		let start = range.start as usize;
		&self.slots[start..start + usize::from(range.len)]
	}

	fn insert(&mut self, local: usize, index: usize, object: Object) {
		self.make_room(local);
		let range = &mut self.ranges[local];
		let start = range.start as usize;
		let len = usize::from(range.len);
		range.len += 1;
		self.slots
			.copy_within(start + index..start + len, start + index + 1);
		self.slots[start + index] = object;
	}

	fn remove(&mut self, local: usize, index: usize) -> Object {
		let range = &mut self.ranges[local];
		let start = range.start as usize;
		let len = usize::from(range.len);
		let removed = self.slots[start + index];
		self.slots
			.copy_within(start + index + 1..start + len, start + index);
		range.len -= 1;
		if range.len == 0 {
			let (freed_start, freed_room) = (range.start, range.room);
			range.room = NO_ROOM;
			self.give_back_range(freed_start, freed_room);
		}
		removed
	}

	fn fill(&mut self, local: usize, objects: &[Object]) {
		if objects.is_empty() {
			return;
		}
		let room = smallest_room_for::<FIRST>(objects.len());
		let start = self.take_range(room);
		self.slots[start as usize..start as usize + objects.len()].copy_from_slice(objects);
		self.ranges[local] = SquareRange {
			start,
			len: objects.len() as u16,
			room,
		};
	}

	fn trim(&mut self) {
		self.slots
			.shrink_to(self.slots.len() + ARENA_HEADROOM_SLOTS);
	}
}

/// One arena of object slots per chunk. Each square owns a range in it; a full range moves to a bigger one and the
/// old one goes to a free list of its size.
pub struct ChunkArenas<const FIRST: usize> {
	chunks: Vec<ChunkArena<FIRST>>,
}

/// Rooms of 2, 3, 4, 6, 8, ...: no spare room for a typical square.
pub type TightArenas = ChunkArenas<0>;
/// Rooms of 4, 6, 8, 12, ...: a square of up to four objects can take one more without moving.
pub type RoomyArenas = ChunkArenas<2>;

impl<const FIRST: usize> SquareLayout for ChunkArenas<FIRST> {
	const NAME: &'static str = if FIRST == 0 {
		"chunk arena, rooms from 2"
	} else {
		"chunk arena, rooms from 4"
	};

	fn new(squares: usize) -> Self {
		ChunkArenas {
			chunks: (0..squares / SQUARES_PER_CHUNK)
				.map(|_| ChunkArena::<FIRST>::new())
				.collect(),
		}
	}

	fn fill_square(&mut self, square: usize, objects: &[Object]) {
		self.chunks[chunk_of(square)].fill(square % SQUARES_PER_CHUNK, objects);
	}

	fn finish_build(&mut self) {
		self.chunks.iter_mut().for_each(ChunkArena::<FIRST>::trim);
	}

	fn objects(&self, square: usize) -> &[Object] {
		self.chunks[chunk_of(square)].list(square % SQUARES_PER_CHUNK)
	}

	fn push(&mut self, square: usize, object: Object) {
		let local = square % SQUARES_PER_CHUNK;
		let end = self.chunks[chunk_of(square)].ranges[local].len;
		self.chunks[chunk_of(square)].insert(local, usize::from(end), object);
	}

	fn insert(&mut self, square: usize, index: usize, object: Object) {
		self.chunks[chunk_of(square)].insert(square % SQUARES_PER_CHUNK, index, object);
	}

	fn remove(&mut self, square: usize, index: usize) -> Object {
		self.chunks[chunk_of(square)].remove(square % SQUARES_PER_CHUNK, index)
	}

	fn replace(&mut self, square: usize, index: usize, object: Object) {
		let local = square % SQUARES_PER_CHUNK;
		let chunk = &mut self.chunks[chunk_of(square)];
		let start = chunk.ranges[local].start as usize;
		chunk.slots[start + index] = object;
	}
}

// ---------------------------------------------------------------------------------------------------------------
// The store: a layout plus the per-chunk dirty bits that every edit sets

/// A layout plus one dirty bit per chunk, set by every edit (what replication and saving read).
pub struct Store<L: SquareLayout> {
	pub layout: L,
	dirty_bits: Vec<u64>,
	squares: usize,
}

impl<L: SquareLayout> Store<L> {
	pub fn new(squares: usize) -> Self {
		let chunks = squares / SQUARES_PER_CHUNK;
		Store {
			layout: L::new(squares),
			dirty_bits: vec![0; chunks.div_ceil(64)],
			squares,
		}
	}

	pub fn squares(&self) -> usize {
		self.squares
	}

	fn mark_dirty(&mut self, square: usize) {
		let chunk = chunk_of(square);
		self.dirty_bits[chunk >> 6] |= 1 << (chunk & 63);
	}

	pub fn clear_dirty(&mut self) {
		self.dirty_bits.fill(0);
	}

	/// Chunks edited since the last `clear_dirty`, in ascending order.
	pub fn dirty_chunks(&self) -> Vec<usize> {
		(0..self.squares / SQUARES_PER_CHUNK)
			.filter(|&chunk| self.dirty_bits[chunk >> 6] >> (chunk & 63) & 1 != 0)
			.collect()
	}

	pub fn objects(&self, square: usize) -> &[Object] {
		self.layout.objects(square)
	}

	pub fn place_at_end(&mut self, square: usize, object: Object) {
		self.layout.push(square, object);
		self.mark_dirty(square);
	}

	pub fn place_at(&mut self, square: usize, index: usize, object: Object) {
		self.layout.insert(square, index, object);
		self.mark_dirty(square);
	}

	pub fn remove_at(&mut self, square: usize, index: usize) -> Object {
		self.mark_dirty(square);
		self.layout.remove(square, index)
	}

	pub fn replace_at(&mut self, square: usize, index: usize, object: Object) {
		self.layout.replace(square, index, object);
		self.mark_dirty(square);
	}
}
