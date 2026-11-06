//! The stale-handle check over the entity store.
//!
//! Lua holds engine objects as userdata that carry a [`HandleBits`] (the raw handle and its kind code, as
//! `pz_entities::Handle::to_raw` produces them). Before a method runs, `pz-lua` asks the [`HandleResolver`] whether
//! the handle still names a live entity of that kind. A stale or wrong-kind handle becomes a bridge-style Lua error
//! that the bridge also logs (owner decision 2026-11-04, spec/QUESTIONS.md "lua.bridge.stale-handle.001"); it never
//! reads another entity that reuses the slot.

use std::cell::RefCell;
use std::rc::Rc;

use pz_entities::{Entities, EntityError, Handle};
use pz_lua::{HandleBits, HandleResolver, HandleStatus};

/// The entity store as the Lua side shares it with the simulation: the host keeps one and lends it out between calls.
pub type SharedEntities = Rc<RefCell<Entities>>;

/// What the store says about the handle that `bits` names.
pub fn handle_status(entities: &Entities, bits: HandleBits) -> HandleStatus {
	// Bits that cannot belong to any handle (generation zero, a kind code nobody uses) name nothing.
	let Some(handle) = Handle::from_raw(bits.raw, bits.kind) else {
		return HandleStatus::Stale;
	};
	match entities.resolve(handle) {
		Ok(_) => HandleStatus::Live,
		Err(EntityError::WrongKind) => HandleStatus::WrongKind,
		Err(_) => HandleStatus::Stale,
	}
}

/// Checks Lua handles against a shared entity store.
pub struct EntityHandleResolver {
	entities: SharedEntities,
}

impl EntityHandleResolver {
	/// A resolver over `entities`.
	pub fn new(entities: SharedEntities) -> EntityHandleResolver {
		EntityHandleResolver { entities }
	}
}

impl HandleResolver for EntityHandleResolver {
	fn status(&self, handle: HandleBits) -> HandleStatus {
		// A store that is being changed right now cannot vouch for anything; refusing is the safe answer.
		match self.entities.try_borrow() {
			Ok(entities) => handle_status(&entities, handle),
			Err(_) => HandleStatus::Stale,
		}
	}
}
