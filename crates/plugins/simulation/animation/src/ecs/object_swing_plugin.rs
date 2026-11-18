//! The plugin that makes a toggled door or gate swing: it gives the app the sprites that swing and moves the swings on each update.

use std::sync::Mutex;

use pz_entities::{Plugin, PluginCtx};
use pz_stages::SimStage;
use pz_world::{ObjectSwings, SharedObjectSwings, SwingClips};

use crate::ecs::systems::advance_object_swings::{a_door_swings, advance_object_swings};

/// Gives the world's `ObjectSwings` the sprites of the install that swing and the length of their clips, and runs the swings. Needs the world plugin
/// (the toggle starts a swing) and the time plugin (the update's multiplier).
pub struct ObjectSwingPlugin {
	clips: Mutex<Option<SwingClips>>,
}

impl ObjectSwingPlugin {
	/// A plugin whose doors swing as `clips` say.
	pub fn with_clips(clips: SwingClips) -> ObjectSwingPlugin {
		ObjectSwingPlugin {
			clips: Mutex::new(Some(clips)),
		}
	}
}

impl Plugin for ObjectSwingPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		let clips = self.clips.lock().expect("the plugin's clips lock").take();
		if let Some(clips) = clips {
			ctx.resources.insert(SharedObjectSwings::new(ObjectSwings::with_clips(clips)));
		}
		ctx.add_system(SimStage::Animation, advance_object_swings).run_if(a_door_swings);
	}
}
