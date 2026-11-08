//! The window plugin: windows as entities, and the frame's Pump, Update and Last systems for them.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_input::InputPlugin;
use pz_stages::FrameStage;

use crate::ecs::resources::client_ticks::ClientTicks;
use crate::ecs::resources::loop_control::LoopControl;
use crate::ecs::resources::platform_queue::PlatformQueue;
use crate::ecs::resources::pump_mode::ResourcePumpMode;
use crate::ecs::resources::window_events::WindowEvents;
use crate::ecs::systems::event_flush::event_flush;
use crate::ecs::systems::event_pump::event_pump;
use crate::ecs::systems::window_cleanup::window_cleanup;
use crate::ecs::systems::window_create::window_create;
use crate::ecs::systems::window_update::window_update;

/// Gives an app the window resources and the systems that pump events and keep real windows in line with their entities.
///
/// The window library's [`SdlBackend`](crate::SdlBackend) is started by the program on its main thread and inserted before the
/// plugin is built; without it the systems do nothing, which is how the flush is tested without a window.
pub struct WindowPlugin;

impl Plugin for WindowPlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![InputPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_missing::<LoopControl>(ctx);
		insert_missing::<ResourcePumpMode>(ctx);
		insert_missing::<PlatformQueue>(ctx);
		insert_missing::<WindowEvents>(ctx);
		insert_missing::<ClientTicks>(ctx);

		ctx.add_exclusive(FrameStage::Pump, event_pump);
		ctx.add_exclusive(FrameStage::Pump, event_flush).after(event_pump);
		ctx.add_exclusive(FrameStage::Update, window_create);
		ctx.add_exclusive(FrameStage::Update, window_update).after(window_create);
		ctx.add_exclusive(FrameStage::Last, window_cleanup);
	}
}

fn insert_missing<T: Default + Send + Sync + 'static>(ctx: &mut PluginCtx<'_>) {
	if !ctx.resources.contains::<T>() {
		ctx.resources.insert(T::default());
	}
}
