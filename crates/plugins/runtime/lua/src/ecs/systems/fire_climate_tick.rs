//! Climate stage, before the manager works: `OnClimateTick(manager)` for the game minute the manager worked on in the update before (live-start LS18, LS21
//! step 3: measured, always one update after `EveryOneMinute`).

use pz_climate::ClimateManager;
use pz_entities::Resources;
use pz_entities::hecs::World;

use crate::ecs::lua_thread::{fire_now, with_link};

const EVENT: &str = "OnClimateTick";

/// Fires the event when the manager worked since the last time, after telling the Lua's getters what the manager reads now.
pub fn fire_climate_tick(
	world: &mut World,
	resources: &Resources,
) {
	let worked = {
		let Some(mut manager) = resources.write::<ClimateManager>() else {
			return;
		};
		if !manager.take_minute_tick() {
			return;
		}
		manager.clone()
	};
	let manager_object = with_link(|link| {
		link.set_climate(worked);
		link.climate_manager().cloned()
	})
	.flatten();
	if let Some(object) = manager_object {
		fire_now(world, resources, EVENT, &[object]);
	}
}
