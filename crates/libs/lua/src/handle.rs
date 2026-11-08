//! Names of engine objects as Lua sees them, and the check that a name still points at something alive.
//!
//! `pz-lua` knows nothing about entities. A handle reaches Lua as userdata holding [`HandleBits`]: the raw name and
//! the kind code that `pz-entities::Handle::to_raw` produces (generation in the high half of the raw name, slot in the
//! low half). Before a method runs on such a userdata, the host's [`HandleResolver`] says whether the handle is
//! still live; `pz-lua-api` implements it over `Entities::resolve`. A stale or wrong-kind handle becomes a Lua
//! error, never another entity's data.

/// The raw parts of an entity handle, opaque to this crate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HandleBits {
	/// Slot and generation, packed by the entity store.
	pub raw: u64,
	/// The entity kind code. Objects that are not entities (stand-ins, tests) use codes the host reserves.
	pub kind: u8,
}

/// The kind code of constant objects (`Class.NAME` values that are Java values, spec V12, V13): they name no entity and
/// never go stale.
pub const CONSTANT_KIND: u8 = 250;

/// The kind code of objects the host keeps for the whole life of the VM (holders such as the overlay registry): they
/// name no entity and never go stale.
pub const HOST_OBJECT_KIND: u8 = 249;

impl HandleBits {
	/// True for the objects of the two host-owned kinds, which the host's resolver is never asked about.
	pub fn never_stale(self) -> bool {
		self.kind == CONSTANT_KIND || self.kind == HOST_OBJECT_KIND
	}
}

/// What the host says about a handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleStatus {
	/// The entity is alive and is of the claimed kind.
	Live,
	/// The entity was despawned (its slot may hold another entity now).
	Stale,
	/// The slot holds an entity of a different kind than the handle claims.
	WrongKind,
}

/// The host side of the stale-handle check.
pub trait HandleResolver {
	/// Whether `handle` still names a live entity of its kind.
	fn status(&self, handle: HandleBits) -> HandleStatus;
}

/// The resolver a new [`Lua`](crate::Lua) starts with: every handle is live. For objects that are not entities.
pub struct EveryHandleLive;

impl HandleResolver for EveryHandleLive {
	fn status(&self, _handle: HandleBits) -> HandleStatus {
		HandleStatus::Live
	}
}
