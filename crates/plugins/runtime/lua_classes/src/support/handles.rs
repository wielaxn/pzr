//! How a character reaches Lua and comes back: its entity as the bits of a Lua handle, and the stale-handle check.
//!
//! Lua holds engine objects as userdata that carry a [`HandleBits`] (a raw name and a kind code). A character's name is
//! its entity's own (`Entity::to_bits`, which carries the slot and the generation), so a despawned character is a stale
//! handle and a new character in the same slot is not mistaken for it (owner decision 2026-11-04, spec/QUESTIONS.md
//! "lua.bridge.stale-handle.001"). The check never reads another entity that reuses the slot.

use pz_entities::hecs::{Entity, World};
use pz_lua::{HandleBits, HandleStatus};

/// The kind code of a handle that names a character. The sim API's own objects use `API_OBJECT_KIND`.
pub const CHARACTER_KIND: u8 = 1;

/// The bits that name `character` in Lua.
pub fn character_bits(character: Entity) -> HandleBits {
	HandleBits {
		raw: character.to_bits().get(),
		kind: CHARACTER_KIND,
	}
}

/// The character `bits` names, when it is a character handle.
pub fn character_of(bits: HandleBits) -> Option<Entity> {
	if bits.kind != CHARACTER_KIND {
		return None;
	}
	Entity::from_bits(bits.raw)
}

/// What the world says about the character handle `bits` names: live, stale (gone, or bits that cannot name an entity), or a live
/// entity named under another kind code.
pub fn handle_status(
	world: &World,
	bits: HandleBits,
) -> HandleStatus {
	let Some(entity) = Entity::from_bits(bits.raw) else {
		return HandleStatus::Stale;
	};
	if !world.contains(entity) {
		return HandleStatus::Stale;
	}
	if bits.kind == CHARACTER_KIND {
		HandleStatus::Live
	} else {
		HandleStatus::WrongKind
	}
}
