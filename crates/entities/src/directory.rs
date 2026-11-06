//! The directory: the one indirection between a [`Handle`](crate::Handle) and where its entity lives now.
//!
//! A handle names a directory slot and the generation that slot had when the entity was spawned. The slot says
//! which shard holds the entity and the entity's id inside that shard. Moving an entity to another shard changes
//! the slot and nothing else, so every handle, dirty mark and Lua userdata that names the entity stays right.
//! Despawning bumps the slot's generation, so a handle kept past the entity's life is stale for good, whatever
//! reuses the slot or the shard-local id afterwards.
//!
//! The directory also holds the entity's kind, so checking a handle's kind needs no look into the shard.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::EntityError;
use crate::handle::{EntityId, Handle};
use crate::kind::EntityKind;
use crate::shard::ShardId;

/// The generation every slot has the first time it is used. Zero is never a generation.
pub(crate) const FIRST_GENERATION: u32 = 1;

/// The slot number a component carries until the directory has assigned one (an entity spawned by deferred
/// commands).
pub(crate) const UNASSIGNED_SLOT: u32 = u32::MAX;

/// What every entity carries so that its shard-local id can be turned back into its handle: its kind and the
/// directory slot and generation of its handle. Not re-exported, so no caller can name, change or remove it.
#[derive(Clone, Copy, Debug)]
pub struct Identity {
	pub(crate) kind: EntityKind,
	pub(crate) slot: u32,
	pub(crate) generation: u32,
}

impl Identity {
	/// The identity of an entity whose slot the directory assigns when the spawn is applied.
	pub(crate) fn unassigned(kind: EntityKind) -> Identity {
		Identity {
			kind,
			slot: UNASSIGNED_SLOT,
			generation: 0,
		}
	}

	pub(crate) fn of_handle(handle: Handle) -> Identity {
		Identity {
			kind: handle.kind(),
			slot: handle.slot(),
			generation: handle.generation(),
		}
	}

	pub(crate) fn is_assigned(self) -> bool {
		self.slot != UNASSIGNED_SLOT
	}

	pub(crate) fn handle(self) -> Handle {
		Handle::new(self.slot, self.generation, self.kind)
	}
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SlotState {
	/// Free: the next entity to use the slot gets `generation`.
	Vacant,
	/// A handle was given out by `reserve`; the entity does not exist yet.
	Reserved,
	/// An entity lives here.
	Live,
}

#[derive(Clone, Copy, Debug)]
struct Slot {
	generation: u32,
	shard: ShardId,
	kind: EntityKind,
	state: SlotState,
	local: EntityId,
}

impl Slot {
	fn vacant() -> Slot {
		Slot {
			generation: FIRST_GENERATION,
			shard: ShardId::MAIN,
			kind: EntityKind::Player,
			state: SlotState::Vacant,
			local: EntityId::DANGLING,
		}
	}
}

/// Where a live entity is: the shard and its id inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Location {
	pub shard: ShardId,
	pub local: EntityId,
}

/// A slot handed out by `reserve` that the directory has not recorded yet.
struct Reservation {
	slot: u32,
	kind: EntityKind,
}

#[derive(Default)]
pub(crate) struct Directory {
	slots: Vec<Slot>,
	free: Vec<u32>,
	/// The first slot number nobody has used; slots below it exist in `slots` once `grow_to_fit` ran.
	next_fresh: AtomicU32,
	reservations: Mutex<Vec<Reservation>>,
}

impl Directory {
	/// Takes a slot for a new entity: a freed one if there is one, a fresh one otherwise.
	pub fn claim(&mut self) -> (u32, u32) {
		let slot = match self.free.pop() {
			Some(slot) => slot,
			None => {
				let fresh = self.next_fresh.get_mut();
				let slot = *fresh;
				*fresh += 1;
				self.grow_to_fit(slot);
				slot
			}
		};
		(slot, self.slots[slot as usize].generation)
	}

	pub fn set_live(&mut self, slot: u32, kind: EntityKind, location: Location) {
		let entry = &mut self.slots[slot as usize];
		entry.kind = kind;
		entry.shard = location.shard;
		entry.local = location.local;
		entry.state = SlotState::Live;
	}

	/// Hands out a slot for an entity that deferred commands will create. Works through a shared reference, so a
	/// parallel phase may reserve; the slot is recorded at the next boundary.
	pub fn reserve(&self, kind: EntityKind) -> Handle {
		let slot = self.next_fresh.fetch_add(1, Ordering::Relaxed);
		self.reservations
			.lock()
			.expect("reservation list is never poisoned: pushes cannot panic")
			.push(Reservation { slot, kind });
		Handle::new(slot, FIRST_GENERATION, kind)
	}

	/// Records the slots handed out by `reserve` since the last boundary.
	pub fn record_reservations(&mut self) {
		let pending = std::mem::take(
			self.reservations
				.get_mut()
				.expect("reservation list is never poisoned: pushes cannot panic"),
		);
		for reservation in pending {
			self.grow_to_fit(reservation.slot);
			let entry = &mut self.slots[reservation.slot as usize];
			entry.kind = reservation.kind;
			entry.state = SlotState::Reserved;
		}
	}

	pub fn is_reserved(&self, slot: u32) -> bool {
		self.slots
			.get(slot as usize)
			.is_some_and(|entry| entry.state == SlotState::Reserved)
	}

	/// Frees the slot of a despawned entity. Does nothing if `generation` is not the slot's current one, so a
	/// repeated or late free never frees the slot's next occupant.
	pub fn free(&mut self, slot: u32, generation: u32) {
		let Some(entry) = self.slots.get_mut(slot as usize) else {
			return;
		};
		if entry.generation != generation || entry.state != SlotState::Live {
			return;
		}
		entry.state = SlotState::Vacant;
		entry.local = EntityId::DANGLING;
		entry.generation = next_generation(generation);
		self.free.push(slot);
	}

	/// Points a live slot at a new place. The handle does not change.
	pub fn relocate(&mut self, slot: u32, location: Location) {
		let entry = &mut self.slots[slot as usize];
		entry.shard = location.shard;
		entry.local = location.local;
	}

	/// Where the handle's entity is, or why the handle is no good: `Stale` unless the slot holds a live entity of
	/// the handle's generation, `WrongKind` if that entity is of another kind.
	pub fn locate(&self, handle: Handle) -> Result<Location, EntityError> {
		let entry = self
			.slots
			.get(handle.slot() as usize)
			.ok_or(EntityError::Stale)?;
		if entry.generation != handle.generation() || entry.state != SlotState::Live {
			return Err(EntityError::Stale);
		}
		if entry.kind != handle.kind() {
			return Err(EntityError::WrongKind);
		}
		Ok(Location {
			shard: entry.shard,
			local: entry.local,
		})
	}

	/// True while the handle names a live entity of the kind it claims.
	pub fn is_alive(&self, handle: Handle) -> bool {
		self.locate(handle).is_ok()
	}

	fn grow_to_fit(&mut self, slot: u32) {
		if self.slots.len() <= slot as usize {
			self.slots.resize(slot as usize + 1, Slot::vacant());
		}
	}
}

/// The generation after `generation`, skipping zero when the counter wraps.
fn next_generation(generation: u32) -> u32 {
	generation.checked_add(1).unwrap_or(FIRST_GENERATION)
}
