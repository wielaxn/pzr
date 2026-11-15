//! Net stage, before `OnTick`: a window a character's state opened or shut tells the Lua a container changed (spec world-interaction WI11).

use pz_actors::WindowFlips;
use pz_entities::Resources;
use pz_entities::hecs::World;

use crate::ecs::lua_thread::fire_now;

const CONTAINER_UPDATE: &str = "OnContainerUpdate";

/// Fires `OnContainerUpdate` once for each window the update's states flipped.
pub fn fire_window_flips(
	world: &mut World,
	resources: &Resources,
) {
	let flips = match resources.write::<WindowFlips>() {
		Some(mut flips) => std::mem::take(&mut flips.0),
		None => return,
	};
	for _ in flips {
		fire_now(world, resources, CONTAINER_UPDATE, &[]);
	}
}
