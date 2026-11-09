//! The animation data of the player kind: the action groups and animation sets, and the folder of the human clips the player plays.

use pz_animation::install::{lazy_clip_store, load_animation_library};
use pz_animation::{AnimationLibrary, ClipStore};

/// The animation set and action group of the player, and the folder of the human clips it plays.
pub const PLAYER_KIND: &str = "player";
const HUMAN_CLIP_FOLDER: &str = "Bob";

/// The animation data of the player kind and the clip files it plays (read when first played). A problem is a warning: the game runs
/// without the animation.
pub fn load_player_animation(install: &std::path::Path) -> Option<(AnimationLibrary, ClipStore)> {
	let media = install.join("media");
	let loaded = load_animation_library(&media, &[PLAYER_KIND])
		.and_then(|library| Ok((library, lazy_clip_store(&media, &[HUMAN_CLIP_FOLDER])?)));
	match loaded {
		Ok(both) => Some(both),
		Err(why) => {
			eprintln!("WARNING: the player is not animated: {why}");
			None
		}
	}
}
