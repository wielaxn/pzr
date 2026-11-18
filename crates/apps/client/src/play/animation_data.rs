//! The animation data of the player kind: the action groups and animation sets, and the folder of the human clips the player plays.

use pz_animation::install::{lazy_clip_store, load_animation_library};
use pz_animation::{AnimationLibrary, ClipStore};
use pz_zombie_testbed::ZOMBIE_ANIMATION_KIND;

/// The animation set and action group of the player, and the folder of the human clips it plays.
pub const PLAYER_KIND: &str = "player";
const HUMAN_CLIP_FOLDER: &str = "Bob";
/// The folder of the zombie clips the testbed's zombies play.
const ZOMBIE_CLIP_FOLDER: &str = "Zombie";

/// The animation data of the player kind and the clip files it plays (read when first played). A problem is a warning: the game runs
/// without the animation.
pub fn load_player_animation(install: &std::path::Path) -> Option<(AnimationLibrary, ClipStore)> {
	load(install, &[PLAYER_KIND], &[HUMAN_CLIP_FOLDER], "the player is not animated")
}

/// [`load_player_animation`] with the zombie kind and the zombie clips beside the player's, for a debug game that places zombies.
pub fn load_player_and_zombie_animation(
	install: &std::path::Path
) -> Option<(AnimationLibrary, ClipStore)> {
	load(
		install,
		&[PLAYER_KIND, ZOMBIE_ANIMATION_KIND],
		&[HUMAN_CLIP_FOLDER, ZOMBIE_CLIP_FOLDER],
		"the player and the zombies are not animated",
	)
}

fn load(
	install: &std::path::Path,
	kinds: &[&str],
	folders: &[&str],
	warning: &str,
) -> Option<(AnimationLibrary, ClipStore)> {
	let media = install.join("media");
	let loaded = load_animation_library(&media, kinds)
		.and_then(|library| Ok((library, lazy_clip_store(&media, folders)?)));
	match loaded {
		Ok(both) => Some(both),
		Err(why) => {
			eprintln!("WARNING: {warning}: {why}");
			None
		}
	}
}
