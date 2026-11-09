//! Reading the animation data of an install: the action groups and animation sets of the kinds an app animates, and the clip files.

use std::path::Path;

use pz_data_characters::animsets::{ActionGroup, AnimSet, XmlTree};
use pz_data_models::install::{decode_files, files_below};
use pz_data_models::x_text::read_clip_file;

use crate::ecs::resources::animation_library::AnimationLibrary;
use crate::ecs::resources::clip_store::ClipStore;
use crate::ecs::resources::kind_animation::KindAnimation;

/// The clip file whose frames give the skeleton clips are sampled on: the human bind pose (animation-clips AC5).
const HUMAN_SKELETON_CLIP: &str = "Bob/Bob_TPose";

/// Reads the action group and the animation set of each kind (`player`, `zombie`...) from the install's `media` folder.
pub fn load_animation_library(
	media: &Path,
	kinds: &[&str],
) -> Result<AnimationLibrary, String> {
	let groups = XmlTree::read_subfolders(&media.join("actiongroups"), kinds)
		.map_err(|e| format!("action groups: {e}"))?;
	let sets = XmlTree::read_subfolders(&media.join("AnimSets"), kinds)
		.map_err(|e| format!("animation sets: {e}"))?;
	let mut library = AnimationLibrary::default();
	for kind in kinds {
		let group =
			ActionGroup::read(&groups, kind).ok_or_else(|| format!("no action group {kind}"))?;
		library.add(
			kind,
			KindAnimation {
				group,
				set: AnimSet::read(&sets, kind),
			},
		);
	}
	Ok(library)
}

/// Reads the clip files of the given folders of `media/anims_X` (`Bob`, `Zombie`...) into a store sampled on the human skeleton. The
/// files are added in path order so which of two clips of one name wins is repeatable (animation-clips AC4).
pub fn load_clip_store(
	media: &Path,
	folders: &[&str],
	threads: usize,
) -> Result<ClipStore, String> {
	load_clip_store_where(media, folders, threads, |_| true)
}

/// Like [`load_clip_store`], but only the files whose name (without the extension) `keep` accepts: an app that animates one kind of
/// actor needs a few dozen of the 1,637 human clips.
pub fn load_clip_store_where(
	media: &Path,
	folders: &[&str],
	threads: usize,
	keep: impl Fn(&str) -> bool,
) -> Result<ClipStore, String> {
	let root = media.join("anims_X");
	let skeleton = skeleton_from(&root)?;
	let mut store = ClipStore::with_skeleton(skeleton);
	for folder in folders {
		let mut paths =
			files_below(&root.join(folder), &["x"]).map_err(|e| format!("{folder}: {e}"))?;
		paths.retain(|path| path.file_stem().and_then(|stem| stem.to_str()).is_some_and(&keep));
		for decoded in decode_files(&paths, threads, |_, bytes| read_clip_file(bytes)) {
			let file = decoded.map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
			file.clips.into_iter().for_each(|clip| {
				store.add(clip);
			});
		}
	}
	Ok(store)
}

fn skeleton_from(anims: &Path) -> Result<pz_skeleton::Skeleton, String> {
	let path = anims.join(format!("{HUMAN_SKELETON_CLIP}.x"));
	let bytes = std::fs::read(&path)
		.or_else(|_| std::fs::read(path.with_extension("X")))
		.map_err(|e| format!("{}: {e}", path.display()))?;
	read_clip_file(&bytes).map_err(|e| e.to_string())?.skeleton().map_err(|e| e.to_string())
}

/// A store that knows the clip files of the given folders of `media/anims_X` by name and reads each when a track first plays it (the
/// directory listing is the whole start-up cost). A clip whose name inside the file differs from the file's (animation-clips AC4: five
/// stock files) is not found by this store; the eager loader finds it.
pub fn lazy_clip_store(
	media: &Path,
	folders: &[&str],
) -> Result<ClipStore, String> {
	let root = media.join("anims_X");
	let mut store = ClipStore::with_skeleton(skeleton_from(&root)?);
	for folder in folders {
		for path in files_below(&root.join(folder), &["x"]).map_err(|e| format!("{folder}: {e}"))? {
			let Some(name) = path.file_stem().and_then(|stem| stem.to_str()).map(str::to_owned)
			else {
				continue;
			};
			store.add_lazy(&name, path, |bytes| {
				read_clip_file(bytes).ok()?.clips.into_iter().next()
			});
		}
	}
	Ok(store)
}
