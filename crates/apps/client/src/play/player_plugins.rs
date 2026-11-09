//! The plugins a played player needs beside the world: the stock's options, the player's movement, the position log, and the animation.

use pz_animation::{ActorAnimationPlugin, AnimationLibrary, AnimationPlugin, ClipStore};
use pz_entities::App;
use pz_options::OptionsPlugin;
use pz_player::PlayerPlugin;

use crate::args::ClientRun;
use crate::ecs::plugin::PositionLogPlugin;

/// Adds the player's plugins to `app`. `animation` is the player's animation data, when it was loaded.
pub fn add_player_plugins(
	app: &mut App,
	run: &ClientRun,
	animation: Option<(AnimationLibrary, ClipStore)>,
) {
	// the stock's options (the run, sprint and double-tap toggles of options.ini) are read from the plugin's resources
	app.add_plugin(OptionsPlugin::from_loaded(run.options.clone()));
	app.add_plugin(PlayerPlugin);
	if let Some(request) = run.position_log.as_ref() {
		app.add_plugin(PositionLogPlugin {
			every: request.every,
		});
	}
	if let Some((library, clips)) = animation {
		app.resources.insert(library);
		app.resources.insert(clips);
		app.add_plugin(ActorAnimationPlugin);
		app.add_plugin(AnimationPlugin);
	}
}
