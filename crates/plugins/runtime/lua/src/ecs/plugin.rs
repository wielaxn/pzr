//! The Lua plugin: the mailbox for events Rust sends to Lua, and the boundary steps that deliver them.

use pz_entities::{Plugin, PluginCtx};
use pz_stages::{SimStage, insert_unless_present};

use crate::ecs::resources::lua_events::{LuaEventErrors, LuaEvents};
use crate::ecs::systems::deliver_lua_events::deliver_lua_events;

/// The stages after which events are delivered, in the order a tick reaches them: the start of the tick (what was posted between
/// ticks, and what the end of the last tick left), and the end of the tick (everything the tick posted). Lua edits made by a handler
/// at the start of a tick are recorded and applied by the World stage of the same tick.
const DEFAULT_BOUNDARIES: [SimStage; 2] = [SimStage::Clock, SimStage::Audio];

/// Gives an app the Lua event mailbox and one delivery step per boundary stage.
///
/// The VM itself is not a resource (it cannot be sent between threads): the host that owns the simulation thread installs the booted
/// VM's event registry with [`install_registry`](crate::ecs::lua_thread::install_registry). Add this plugin after the plugins whose
/// stages it delivers in, so the step runs last in the stage (an exclusive system keeps the order of registration).
pub struct LuaPlugin {
	boundaries: Vec<SimStage>,
}

impl LuaPlugin {
	/// The plugin with the default boundaries: the start and the end of a tick.
	pub fn new() -> LuaPlugin {
		LuaPlugin {
			boundaries: DEFAULT_BOUNDARIES.to_vec(),
		}
	}

	/// The plugin delivering after the given stages instead.
	pub fn after(stages: &[SimStage]) -> LuaPlugin {
		LuaPlugin {
			boundaries: stages.to_vec(),
		}
	}
}

impl Default for LuaPlugin {
	fn default() -> LuaPlugin {
		LuaPlugin::new()
	}
}

impl Plugin for LuaPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_unless_present(ctx, LuaEvents::default());
		insert_unless_present(ctx, LuaEventErrors::default());
		for stage in &self.boundaries {
			ctx.add_exclusive(*stage, deliver_lua_events).named(delivery_name(*stage));
		}
	}
}

/// The name of the delivery step of a stage, for plans and errors.
fn delivery_name(stage: SimStage) -> &'static str {
	match stage {
		SimStage::Clock => "deliver_lua_events_at_tick_start",
		SimStage::Audio => "deliver_lua_events_at_tick_end",
		_ => "deliver_lua_events_after_stage",
	}
}
