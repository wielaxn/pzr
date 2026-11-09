//! The clips actors play, with the skeleton they play on.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::OnceLock;

use pz_skeleton::{Clip, ClipBinding, ClipLibrary, Skeleton};

/// Turns the bytes of a clip file into its clip.
pub type ClipReader = fn(&[u8]) -> Option<Clip>;

/// A clip file that is read the first time something asks for the clip.
#[derive(Debug)]
struct LazyClip {
	path: PathBuf,
	loaded: OnceLock<Option<(Clip, Option<ClipBinding>)>>,
}

/// The clips of the app and, when poses are wanted, the skeleton they are sampled on. Without a skeleton the animator still runs (time,
/// weights, root motion, events); only the pose is not made. Clips are added whole (`add`) or named by their file (`add_lazy`), which is
/// read when a track first plays the clip: the player's sets name 1,409 clips and a walk plays a dozen.
#[derive(Debug, Default)]
pub struct ClipStore {
	clips: ClipLibrary,
	skeleton: Option<Skeleton>,
	bindings: HashMap<String, ClipBinding>,
	lazy: HashMap<String, LazyClip>,
	reader: Option<ClipReader>,
}

impl ClipStore {
	/// A store whose clips are sampled on `skeleton`.
	pub fn with_skeleton(skeleton: Skeleton) -> ClipStore {
		ClipStore {
			skeleton: Some(skeleton),
			..ClipStore::default()
		}
	}

	/// Adds a clip (the first definition of a name wins); returns false when the name was taken.
	pub fn add(
		&mut self,
		clip: Clip,
	) -> bool {
		let key = clip.name.to_ascii_lowercase();
		let binding = self.skeleton.as_ref().map(|skeleton| ClipBinding::new(skeleton, &clip));
		if !self.clips.add(clip) {
			return false;
		}
		if let Some(binding) = binding {
			self.bindings.insert(key, binding);
		}
		true
	}

	/// Names a clip by its file: `read` turns the file's bytes into the clip when it is first asked for. The clip is found under `name`
	/// (the file's name without the extension, matched ignoring case). The first file of a name wins.
	pub fn add_lazy(
		&mut self,
		name: &str,
		path: PathBuf,
		read: ClipReader,
	) {
		self.reader = Some(read);
		self.lazy.entry(name.to_ascii_lowercase()).or_insert(LazyClip {
			path,
			loaded: OnceLock::new(),
		});
	}

	fn lazy_clip(
		&self,
		name: &str,
	) -> Option<&(Clip, Option<ClipBinding>)> {
		let lazy = self.lazy.get(&name.to_ascii_lowercase())?;
		lazy.loaded
			.get_or_init(|| {
				let read = self.reader?;
				let clip = read(&std::fs::read(&lazy.path).ok()?)?;
				let binding =
					self.skeleton.as_ref().map(|skeleton| ClipBinding::new(skeleton, &clip));
				Some((clip, binding))
			})
			.as_ref()
	}

	pub fn clip(
		&self,
		name: &str,
	) -> Option<&Clip> {
		self.clips.get(name).or_else(|| self.lazy_clip(name).map(|(clip, _)| clip))
	}

	pub fn binding(
		&self,
		name: &str,
	) -> Option<&ClipBinding> {
		self.bindings
			.get(&name.to_ascii_lowercase())
			.or_else(|| self.lazy_clip(name).and_then(|(_, binding)| binding.as_ref()))
	}

	pub fn skeleton(&self) -> Option<&Skeleton> {
		self.skeleton.as_ref()
	}

	/// The length of a clip in seconds.
	pub fn duration(
		&self,
		name: &str,
	) -> Option<f32> {
		self.clip(name).map(Clip::duration_seconds)
	}

	/// How many clips are known: the loaded ones and the named files.
	pub fn len(&self) -> usize {
		self.clips.len() + self.lazy.len()
	}

	pub fn is_empty(&self) -> bool {
		self.len() == 0
	}
}
