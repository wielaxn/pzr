//! Zombies stage, before the player's own action update: what the player's movement and animation decided about the hands (spec weapon-equip WE12,
//! WE16). The items of both hands are dropped by the player's `dropHandItems`; a broken weapon leaves by `removeFromHands`. Both are the
//! Lua-visible calls, so the hand events, the container update and the fall of the dropped items fire as for a script's own drop.

use pz_entities::Resources;
use pz_entities::hecs::World;
use pz_player::{HandRequest, HandRequests};

use crate::ecs::lua_thread::{lend_world, with_link};

/// Does the requests of this update in the order they were made. A game with no Lua leaves them (nothing consumes them).
pub fn run_hand_requests(
	world: &mut World,
	resources: &Resources,
) {
	if with_link(|_| ()).is_none() {
		return;
	}
	let pending = match resources.write::<HandRequests>() {
		Some(mut requests) => std::mem::take(&mut requests.0),
		None => return,
	};
	for request in pending {
		lend_world(world, resources, || {
			with_link(|link| match request {
				HandRequest::DropHands {
					player,
					..
				} => link.drop_hand_items(player),
				HandRequest::ReleaseBrokenWeapon {
					player,
				} => link.release_broken_weapon(player),
			})
		});
	}
}
