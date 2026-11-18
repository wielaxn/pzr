//! The plugins a played player needs beside the world: the stock's options, the player's movement, the logs, and the animation.

use pz_animation::{
	ActorAnimationPlugin, AnimationLibrary, AnimationPlugin, ClipStore, ObjectSwingPlugin,
};
use pz_entities::App;
use pz_options::OptionsPlugin;
use pz_player::{PathFollowPlugin, PlayerPlugin};
use pz_world::SwingClips;

use crate::args::BoneKind;
use crate::args::ClientRun;
use crate::ecs::plugin::{BoneLogPlugin, FlagLogPlugin, PlayedViewerPlugin, PositionLogPlugin};
use crate::ecs::resources::bone_samples::WantedUpdates;

/// Keeps the played character's viewer at the character's place; for an app that has the vision plugin (the simulation's and the session's have it).
pub fn add_viewer_plugin(app: &mut App) {
	app.add_plugin(PlayedViewerPlugin);
}

/// Gives the played player a path follower, for an app that has the nav plugin (the simulation's and the session's have it): the walks the shipped Lua
/// asks for are routed and walked.
pub fn add_path_follow(app: &mut App) {
	app.add_plugin(PathFollowPlugin);
}

/// Adds the player's plugins to `app`. `animation` is the player's animation data, when it was loaded.
pub fn add_player_plugins(
	app: &mut App,
	run: &ClientRun,
	animation: Option<(AnimationLibrary, ClipStore)>,
) {
	// the stock's options (the run, sprint and double-tap toggles of options.ini) are read from the plugin's resources
	app.add_plugin(OptionsPlugin::from_loaded(run.options.clone()));
	app.add_plugin(PlayerPlugin);
	// the doors and gates of the install swing when they are toggled (spec render/object-animations OA1 to OA3)
	app.add_plugin(ObjectSwingPlugin::with_clips(SwingClips::open(&run.window.install)));
	if let Some(request) = run.position_log.as_ref() {
		app.add_plugin(PositionLogPlugin {
			every: request.every,
		});
	}
	if let Some(request) = run.flags.as_ref() {
		app.add_plugin(FlagLogPlugin {
			area: request.area,
		});
	}
	if let Some((library, clips)) = animation {
		app.resources.insert(library);
		app.resources.insert(clips);
		app.add_plugin(ActorAnimationPlugin);
		app.add_plugin(AnimationPlugin);
		if let Some(request) = run.bones.as_ref() {
			app.add_plugin(bone_log_plugin(&request.kind));
		}
	}
}

/// The plugin for a bone request: the live log notes every Nth update without the tracks' own matrices, a dump keeps them.
fn bone_log_plugin(kind: &BoneKind) -> BoneLogPlugin {
	match kind {
		BoneKind::Every(every) => BoneLogPlugin {
			wanted: WantedUpdates::Every(*every),
			keep_track_locals: false,
		},
		BoneKind::Shots {
			settle,
			shots,
			..
		} => BoneLogPlugin {
			wanted: WantedUpdates::Shots {
				settle: *settle,
				shots: shots.clone(),
			},
			keep_track_locals: true,
		},
	}
}
