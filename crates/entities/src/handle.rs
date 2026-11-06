//! Handles: what Lua and the network hold to name an entity.
//!
//! A [`Handle`] is a directory slot, the generation that slot had when the entity was spawned, and the entity's
//! kind. It does not say where the entity is stored: the directory ([`Entities::locate`](crate::Entities::locate))
//! knows that, so the handle stays right when the entity moves to another shard. Despawning bumps the slot's
//! generation, so a handle kept past its entity's life never points at whatever reuses the slot: every access
//! reports [`EntityError::Stale`]. The kind lets a binding for one kind of thing refuse another. A handle holds no
//! pointer, and nothing here is `unsafe`: a stale handle is an error value, never undefined behaviour.
//!
//! A handle's raw bits do not fit a Lua number once a slot's generation passes 2^21, so the Lua bridge keeps a
//! [`Handle`] inside userdata instead of converting it to a number
//! ([entity-store spike](../../../docs/plans/spikes/entity-store.md), risk 1).
//!
//! [`EntityId`] is the other kind of name: an entity's id inside one shard. Queries yield it and deferred
//! commands take it. It is quick to use and it is valid only until the entity is despawned or leaves the shard, so
//! keep a [`Handle`] for anything that outlives a phase.

use crate::EntityError;
use crate::kind::EntityKind;

/// Position of the generation in the raw handle: the high half of the 64 bits.
const GENERATION_SHIFT: u32 = 32;

/// An entity's id inside one shard: a slot number plus a generation. Copyable, hashable and orderable; valid as a
/// value after the entity is gone, but names nothing then.
pub type EntityId = hecs::Entity;

/// The id as one 64-bit number (generation in the high half, slot in the low half), for logs. Never zero.
pub fn id_to_raw(id: EntityId) -> u64 {
	id.to_bits().get()
}

/// The id with the given raw number; `None` for numbers that can never be an id (zero, generation zero).
pub fn id_from_raw(raw: u64) -> Option<EntityId> {
	EntityId::from_bits(raw)
}

/// A stable name for an entity: valid while the entity lives, wherever it is stored. This is the value Lua
/// userdata and the network hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Handle {
	slot: u32,
	generation: u32,
	kind: EntityKind,
}

impl Handle {
	pub(crate) fn new(slot: u32, generation: u32, kind: EntityKind) -> Self {
		Handle {
			slot,
			generation,
			kind,
		}
	}

	pub(crate) fn slot(self) -> u32 {
		self.slot
	}

	pub(crate) fn generation(self) -> u32 {
		self.generation
	}

	/// The kind this handle claims the entity has.
	pub fn kind(self) -> EntityKind {
		self.kind
	}

	/// The handle as two plain numbers: the raw name (generation in the high half, slot in the low half) and the
	/// kind code. Never zero.
	pub fn to_raw(self) -> (u64, u8) {
		let raw = (u64::from(self.generation) << GENERATION_SHIFT) | u64::from(self.slot);
		(raw, self.kind.code())
	}

	/// The handle with the given raw parts; `None` when either part cannot belong to a handle. The result may
	/// still be stale or name the wrong kind: `Entities::resolve` decides that.
	pub fn from_raw(raw: u64, kind_code: u8) -> Option<Handle> {
		let generation = (raw >> GENERATION_SHIFT) as u32;
		if generation == 0 {
			return None;
		}
		Some(Handle::new(
			raw as u32,
			generation,
			EntityKind::from_code(kind_code)?,
		))
	}
}

/// Fails with [`EntityError::WrongKind`] unless the two kinds are the same.
pub(crate) fn check_kind(claimed: EntityKind, actual: EntityKind) -> Result<(), EntityError> {
	if claimed == actual {
		Ok(())
	} else {
		Err(EntityError::WrongKind)
	}
}
