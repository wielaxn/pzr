//! Net stage, last of the update: `OnTick(n)` and the count goes up (live-start LS21 step 9).

use pz_entities::Resources;
use pz_entities::hecs::World;
use pz_lua::Value;

use crate::ecs::lua_thread::fire_now;
use crate::ecs::resources::lua_tick_count::LuaTickCount;

const EVENT: &str = "OnTick";

/// Fires the event with the number of updates before this one, then counts the update.
pub fn fire_tick(
	world: &mut World,
	resources: &Resources,
) {
	let count = resources.read::<LuaTickCount>().map_or(0, |count| count.0);
	fire_now(world, resources, EVENT, &[Value::Number(count as f64)]);
	if let Some(mut ticks) = resources.write::<LuaTickCount>() {
		ticks.0 += 1;
	}
}
