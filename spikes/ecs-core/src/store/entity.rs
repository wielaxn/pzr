//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! Entity ids with generations, the id allocator with reservation (a handle before the spawn is applied),
//! and the table from an entity index to its place in an archetype.

use std::num::NonZeroU32;
use std::sync::atomic::{AtomicI64, Ordering};

/// Generational entity handle: a slot index and a generation that changes every time the slot is reused.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Entity {
	generation: NonZeroU32,
	index: u32,
}

impl std::fmt::Debug for Entity {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "Entity({}v{})", self.index, self.generation)
	}
}

impl Entity {
	pub(crate) fn new(index: u32, generation: NonZeroU32) -> Self {
		Self { generation, index }
	}

	/// Slot index.
	pub fn index(self) -> u32 {
		self.index
	}

	/// Generation of the slot when this handle was made.
	pub fn generation(self) -> u32 {
		self.generation.get()
	}

	/// Lossless 64-bit form (generation in the high half); never zero.
	pub fn to_bits(self) -> u64 {
		(u64::from(self.generation.get()) << 32) | u64::from(self.index)
	}

	/// Rebuilds a handle from `to_bits`; `None` when the generation is zero.
	pub fn from_bits(bits: u64) -> Option<Self> {
		let generation = NonZeroU32::new((bits >> 32) as u32)?;
		Some(Self {
			generation,
			index: bits as u32,
		})
	}
}

/// Where an entity lives: an archetype and a row counted over all its pages.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Location {
	pub archetype: u32,
	pub row: u32,
}

const NOT_PLACED: u32 = u32::MAX;

#[derive(Clone, Copy)]
struct Meta {
	generation: NonZeroU32,
	location: Location,
}

const FIRST_GENERATION: NonZeroU32 = NonZeroU32::MIN;

/// The allocator and the location table.
///
/// `reserve` works through `&self` (an atomic cursor over the free list, then fresh indices past the table),
/// so a system can get a handle for a deferred spawn. `flush` makes the reserved slots real; every `&mut`
/// operation calls it first.
pub(crate) struct Entities {
	meta: Vec<Meta>,
	free: Vec<u32>,
	// Number of free-list entries not yet reserved; negative means fresh indices past `meta` were handed out.
	free_cursor: AtomicI64,
	live: u32,
}

impl Entities {
	pub fn new() -> Self {
		Self {
			meta: Vec::new(),
			free: Vec::new(),
			free_cursor: AtomicI64::new(0),
			live: 0,
		}
	}

	pub fn len(&self) -> u32 {
		self.live
	}

	/// Hands out a handle now; the entity exists only after `place`.
	pub fn reserve(&self) -> Entity {
		let n = self.free_cursor.fetch_sub(1, Ordering::Relaxed);
		if n > 0 {
			let index = self.free[(n - 1) as usize];
			Entity::new(index, self.meta[index as usize].generation)
		} else {
			// n is 0 for the first fresh index, -1 for the second, and so on.
			let index = self.meta.len() as i64 - n;
			Entity::new(index as u32, FIRST_GENERATION)
		}
	}

	/// Makes the reserved slots real (unplaced) and trims the free list.
	pub fn flush(&mut self) {
		let cursor = *self.free_cursor.get_mut();
		let new_free_len = cursor.max(0) as usize;
		if cursor < 0 {
			let fresh = (-cursor) as usize;
			let placeholder = Meta {
				generation: FIRST_GENERATION,
				location: Location {
					archetype: NOT_PLACED,
					row: 0,
				},
			};
			self.meta.resize(self.meta.len() + fresh, placeholder);
		}
		self.free.truncate(new_free_len);
		*self.free_cursor.get_mut() = new_free_len as i64;
	}

	/// Allocates and returns a fresh handle (not yet placed).
	pub fn alloc(&mut self) -> Entity {
		self.flush();
		if let Some(index) = self.free.pop() {
			*self.free_cursor.get_mut() = self.free.len() as i64;
			return Entity::new(index, self.meta[index as usize].generation);
		}
		let index = self.meta.len() as u32;
		self.meta.push(Meta {
			generation: FIRST_GENERATION,
			location: Location {
				archetype: NOT_PLACED,
				row: 0,
			},
		});
		Entity::new(index, FIRST_GENERATION)
	}

	/// Records where an allocated or reserved entity lives. False when the handle is stale.
	pub fn place(&mut self, entity: Entity, location: Location) -> bool {
		self.flush();
		match self.meta.get_mut(entity.index as usize) {
			Some(m) if m.generation == entity.generation && m.location.archetype == NOT_PLACED => {
				m.location = location;
				self.live += 1;
				true
			}
			_ => false,
		}
	}

	/// The place of a live entity.
	pub fn locate(&self, entity: Entity) -> Option<Location> {
		let m = self.meta.get(entity.index as usize)?;
		(m.generation == entity.generation && m.location.archetype != NOT_PLACED)
			.then_some(m.location)
	}

	/// Updates the row of an entity that was moved by a swap-and-pop. The entity is known to be live.
	pub fn set_location(&mut self, index: u32, location: Location) {
		self.meta[index as usize].location = location;
	}

	/// Frees a live entity's slot and bumps the generation.
	pub fn free_entity(&mut self, entity: Entity) {
		self.flush();
		let m = &mut self.meta[entity.index as usize];
		debug_assert!(m.generation == entity.generation);
		m.location.archetype = NOT_PLACED;
		// A generation that wraps to zero is skipped; the slot then lives on with generation 1.
		m.generation =
			NonZeroU32::new(m.generation.get().wrapping_add(1)).unwrap_or(FIRST_GENERATION);
		self.free.push(entity.index);
		*self.free_cursor.get_mut() = self.free.len() as i64;
		self.live -= 1;
	}

	pub fn capacity(&self) -> usize {
		self.meta.len()
	}
}
