//! The Lua events of an update, fired in line from the stages in the measured order (spec/sim/live-start.md LS21): `OnTickEvenPaused` first, the clock's
//! minute events, `OnClimateTick`, the player's timed action update, `OnPlayerUpdate` once the player moved, and `OnTick` last.
//!
//! The events carry Lua objects (the player), so they are fired at once on the thread that owns the VM, not posted to the mailbox of
//! [`LuaPlugin`](crate::ecs::plugin::LuaPlugin). Add this plugin after the plugins whose stages it fires in, so `OnTick` is the last system of the Net
//! stage.

use pz_climate::ClimatePlugin;
use pz_climate::ecs::systems::update_climate::update_climate;
use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_stages::{SimStage, insert_unless_present};
use pz_time::ecs::systems::pace_update::pace_update;

use crate::ecs::resources::clock_marks::ClockMarks;
use crate::ecs::resources::lua_events::LuaEventErrors;
use crate::ecs::resources::lua_tick_count::LuaTickCount;
use crate::ecs::systems::deliver_action_events::deliver_action_events;
use crate::ecs::systems::fire_attack_reports::fire_attack_reports;
use crate::ecs::systems::fire_death_reports::fire_death_reports;
use crate::ecs::systems::fire_climate_tick::fire_climate_tick;
use crate::ecs::systems::fire_clock_events::fire_clock_events;
use crate::ecs::systems::fire_player_update::fire_player_update;
use crate::ecs::systems::fire_tick::fire_tick;
use crate::ecs::systems::fire_tick_even_paused::fire_tick_even_paused;
use crate::ecs::systems::fire_window_flips::fire_window_flips;
use crate::ecs::systems::publish_bare_hands::publish_bare_hands;
use crate::ecs::systems::run_context_requests::run_context_requests;
use crate::ecs::systems::run_hand_requests::run_hand_requests;
use crate::ecs::systems::update_player_action::update_player_action;

/// Fires the update's Lua events from the stages.
pub struct LuaTickEventsPlugin;

impl Plugin for LuaTickEventsPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![ClimatePlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.resources.insert(LuaTickCount::default());
		ctx.resources.insert(ClockMarks::default());
		insert_unless_present(ctx, LuaEventErrors::default());
		ctx.add_exclusive(SimStage::Clock, fire_tick_even_paused).before(pace_update);
		ctx.add_exclusive(SimStage::Clock, publish_bare_hands).after(fire_tick_even_paused);
		ctx.add_exclusive(SimStage::Climate, fire_clock_events);
		// the climate tick of a game minute comes one update after the minute's event: the manager works in the update after the clock's turn
		ctx.add_exclusive(SimStage::Climate, fire_climate_tick).before(update_climate);
		// the player's update is in the Movement stage; the moving objects' events follow it
		ctx.add_exclusive(SimStage::Zombies, update_player_action).before(fire_player_update);
		// what the interact key decided in the Movement stage is done before the player's own events fire: the door is toggled, `OnContextKey` fires
		ctx.add_exclusive(SimStage::Zombies, run_context_requests).before(update_player_action);
		// the items the movement dropped or released leave the hands before the player's own events of the update
		ctx.add_exclusive(SimStage::Zombies, run_hand_requests).before(update_player_action);
		ctx.add_exclusive(SimStage::Zombies, fire_player_update);
		// the animation events of the update reach the player's running action once the nodes have played (its attach and detach end by them)
		ctx.add_exclusive(SimStage::Net, deliver_action_events).before(fire_window_flips);
		// the attack the player's press began and the swing's hit moment fire their events once the nodes have played
		ctx.add_exclusive(SimStage::Net, fire_attack_reports).before(fire_window_flips);
		// the wounds and the deaths of the update fire their events and the death call runs once the animation has played
		ctx.add_exclusive(SimStage::Net, fire_death_reports).before(fire_window_flips);
		// a window the animation's states opened or shut in this update tells the Lua before the update's last event
		ctx.add_exclusive(SimStage::Net, fire_window_flips).before(fire_tick);
		ctx.add_exclusive(SimStage::Net, fire_tick);
	}
}
