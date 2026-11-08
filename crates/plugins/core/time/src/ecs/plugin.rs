//! The time plugin: gives an app its [`UpdatePacing`] and paces each update at the start of the Clock stage.

use pz_entities::{Plugin, PluginCtx};
use pz_stages::SimStage;

use crate::ecs::systems::pace_update::pace_update;
use crate::logic::mode::SimMode;
use crate::logic::multiplier::UpdatePacing;

/// Paces the updates of a world in one [`SimMode`]; the tick rate is the mode's.
pub struct TimePlugin {
	mode: SimMode,
}

impl TimePlugin {
	/// A plugin for a world that runs in `mode`.
	pub fn new(mode: SimMode) -> TimePlugin {
		TimePlugin {
			mode,
		}
	}
}

impl Plugin for TimePlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		if !ctx.resources.contains::<UpdatePacing>() {
			ctx.resources.insert(UpdatePacing::new(self.mode, self.mode.tick_rate()));
		}
		ctx.add_system(SimStage::Clock, pace_update);
	}
}
