//! The input plugin: its resources, and the chain of systems that turns raw events into action state in the Input stage.

use pz_entities::{Plugin, PluginCtx};
use pz_stages::FrameStage;

use crate::ecs::resources::action_state::ResourceActionState;
use crate::ecs::resources::clock::ResourceInputClock;
use crate::ecs::resources::input_map::ResourceInputMap;
use crate::ecs::resources::mouse_state::ResourceMouseState;
use crate::ecs::resources::raw_input::ResourceRawInput;
use crate::ecs::resources::text_input::ResourceTextInput;
use crate::ecs::resources::timing_config::ResourceInputTimingConfig;
use crate::ecs::resources::tracking_state::ResourceInputTrackingState;
use crate::ecs::systems::input_cleanup::input_cleanup;
use crate::ecs::systems::input_post_update::input_post_update;
use crate::ecs::systems::input_pre_update::input_pre_update;
use crate::ecs::systems::input_process_raw::input_process_raw;
use crate::ecs::systems::input_reset_relative::input_reset_relative;
use crate::ecs::systems::input_update_actions::input_update_actions;
use crate::ecs::systems::input_update_chords::input_update_chords;
use crate::ecs::systems::input_update_gestures::input_update_gestures;
use crate::ecs::systems::input_update_holds::input_update_ongoing_holds;
use crate::ecs::systems::input_update_mouse_state::input_update_mouse_state;

/// Gives an app the input resources and the chain of systems that fills the action state.
pub struct InputPlugin;

impl Plugin for InputPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_missing::<ResourceRawInput>(ctx);
		insert_missing::<ResourceInputTrackingState>(ctx);
		insert_missing::<ResourceInputMap>(ctx);
		insert_missing::<ResourceActionState>(ctx);
		insert_missing::<ResourceInputTimingConfig>(ctx);
		insert_missing::<ResourceInputClock>(ctx);
		insert_missing::<ResourceMouseState>(ctx);
		insert_missing::<ResourceTextInput>(ctx);

		let stage = FrameStage::Input;
		ctx.add_system(stage, input_cleanup);
		ctx.add_system(stage, input_pre_update).after(input_cleanup);
		ctx.add_system(stage, input_process_raw).after(input_pre_update);
		ctx.add_system(stage, input_update_chords).after(input_process_raw);
		ctx.add_system(stage, input_update_ongoing_holds).after(input_update_chords);
		ctx.add_system(stage, input_update_actions).after(input_update_ongoing_holds);
		ctx.add_system(stage, input_reset_relative).after(input_update_actions);
		ctx.add_system(stage, input_update_gestures).after(input_reset_relative);
		ctx.add_system(stage, input_update_mouse_state).after(input_process_raw);
		ctx.add_system(stage, input_post_update)
			.after(input_update_gestures)
			.after(input_update_mouse_state);
	}
}

fn insert_missing<T: Default + Send + Sync + 'static>(ctx: &mut PluginCtx<'_>) {
	if !ctx.resources.contains::<T>() {
		ctx.resources.insert(T::default());
	}
}
