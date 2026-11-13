//! Clock stage, first: `OnTickEvenPaused(n)` (spec/sim/live-start.md LS21 step 1).

use pz_entities::Resources;
use pz_entities::hecs::World;
use pz_lua::Value;

use crate::ecs::lua_thread::fire_now;
use crate::ecs::resources::lua_tick_count::LuaTickCount;

/// The event every update fires before anything else moves; the argument is the number of updates so far.
const EVENT: &str = "OnTickEvenPaused";

pub fn fire_tick_even_paused(
	world: &mut World,
	resources: &Resources,
) {
	let count = resources.read::<LuaTickCount>().map_or(0, |count| count.0);
	fire_now(world, resources, EVENT, &[Value::Number(count as f64)]);
}
