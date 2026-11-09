//! The stale-handle check over the host: entity handles go to the world's entities, every other object to the table of
//! targets and, for a view of a character, to the character's entity.

use std::rc::Rc;

use pz_lua::{HandleBits, HandleResolver, HandleStatus};

use super::host::Host;
use super::target::API_OBJECT_KIND;
use crate::support::handles::{character_bits, handle_status};

/// Checks the handles of the sim API's objects.
pub struct WorldHandleResolver {
	host: Rc<Host>,
}

impl WorldHandleResolver {
	pub fn new(host: Rc<Host>) -> WorldHandleResolver {
		WorldHandleResolver {
			host,
		}
	}
}

impl HandleResolver for WorldHandleResolver {
	fn status(
		&self,
		bits: HandleBits,
	) -> HandleStatus {
		// A world that is being changed right now cannot vouch for anything; refusing is the safe answer.
		let Ok(world) = self.host.shared_world().try_borrow() else {
			return HandleStatus::Stale;
		};
		if bits.kind != API_OBJECT_KIND {
			return handle_status(&world.runner.world, bits);
		}
		let Some(target) = self.host.target_of(bits) else {
			return HandleStatus::Stale;
		};
		match target.character() {
			Some(character) => handle_status(&world.runner.world, character_bits(character)),
			None => HandleStatus::Live,
		}
	}
}
