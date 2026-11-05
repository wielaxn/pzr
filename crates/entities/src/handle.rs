//! Handles: what Lua and the network hold to name an entity.
//!
//! An [`EntityId`] is a slot number plus a generation. Despawning bumps the generation, so a handle kept past its
//! entity's life never points at whatever reuses the slot: every access reports [`EntityError::Stale`]. A
//! [`Handle`] adds the entity's kind, so a binding for one kind of thing can refuse another. Neither holds a
//! pointer, and nothing here is `unsafe`: a stale handle is an error value, never undefined behaviour.
//!
//! A handle's raw bits do not fit a Lua number once a slot's generation passes 2^21, so the Lua bridge keeps a
//! [`Handle`] inside userdata instead of converting it to a number
//! ([entity-store spike](../../../docs/plans/spikes/entity-store.md), risk 1).

use crate::EntityError;
use crate::kind::EntityKind;

/// Position of the generation in the raw id: the high half of the 64 bits.
const GENERATION_SHIFT: u32 = 32;

/// A slot number and a generation. Copyable, hashable and orderable; valid as a value after the entity is gone.
pub type EntityId = hecs::Entity;

/// The id as one 64-bit number (generation in the high half, slot in the low half), for logs and the wire.
/// Never zero.
pub fn id_to_raw(id: EntityId) -> u64 {
	id.to_bits().get()
}

/// The id with the given raw number; `None` for numbers that can never be an id (zero, generation zero).
pub fn id_from_raw(raw: u64) -> Option<EntityId> {
	EntityId::from_bits(raw)
}

/// The slot an id occupies in the store's tables. Different entities over time can share a slot.
pub(crate) fn slot_of(id: EntityId) -> usize {
	id.id() as usize
}

/// How many entities have lived in the id's slot before it: 1 for the first occupant, never 0.
pub(crate) fn generation_of(id: EntityId) -> u32 {
	(id_to_raw(id) >> GENERATION_SHIFT) as u32
}

/// An entity id together with the kind the entity had when it was spawned. This is the value Lua userdata holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Handle {
	id: EntityId,
	kind: EntityKind,
}

impl Handle {
	pub(crate) fn new(id: EntityId, kind: EntityKind) -> Self {
		Handle { id, kind }
	}

	/// The entity this handle names.
	pub fn id(self) -> EntityId {
		self.id
	}

	/// The kind this handle claims the entity has.
	pub fn kind(self) -> EntityKind {
		self.kind
	}

	/// The handle as two plain numbers: the raw id and the kind code.
	pub fn to_raw(self) -> (u64, u8) {
		(id_to_raw(self.id), self.kind.code())
	}

	/// The handle with the given raw parts; `None` when either part cannot belong to a handle. The result may
	/// still be stale or name the wrong kind: `Entities::resolve` decides that.
	pub fn from_raw(raw_id: u64, kind_code: u8) -> Option<Handle> {
		Some(Handle::new(
			id_from_raw(raw_id)?,
			EntityKind::from_code(kind_code)?,
		))
	}
}

impl From<Handle> for EntityId {
	fn from(handle: Handle) -> EntityId {
		handle.id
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
