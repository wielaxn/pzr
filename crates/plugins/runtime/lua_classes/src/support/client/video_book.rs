//! The videos the client has open: the loaded runtime, one clip for each file asked for, and the texture object of each (spec/ui/video.md VD16).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pz_video::{BINK_CREDIT, VideoClip, VideoSupport};

use super::texture_book::TextureBook;
use super::video_picture::VideoPicture;

/// Where the videos of the install are.
const VIDEO_FOLDER: &str = "media/videos";
/// A name with this in it is refused (VD16).
const PARENT_PATH: &str = "..";

/// The state of the runtime: not asked for yet, loaded, or off for the run (VD3).
#[derive(Default)]
enum Support {
	#[default]
	NotStarted,
	Running(VideoSupport),
	Off,
}

/// The videos of one client. The runtime is loaded when the first video is asked for, so a client with `doVideoEffects` off never touches it (VD21).
#[derive(Default)]
pub struct VideoBook {
	library: Option<PathBuf>,
	support: Support,
	/// The texture object of each file asked for; none for a file that failed to open, which is not tried again in the run (VD16).
	opened: HashMap<String, Option<usize>>,
	clips: HashMap<usize, VideoClip>,
	notes: Vec<String>,
}

impl VideoBook {
	/// Names the runtime's file; nothing is loaded yet.
	pub fn use_library(
		&mut self,
		path: PathBuf,
	) {
		self.library = Some(path);
	}

	/// The lines the book has to say for the client's log since the last call.
	pub fn take_notes(&mut self) -> Vec<String> {
		std::mem::take(&mut self.notes)
	}

	/// Whether the runtime is loaded and working.
	pub fn is_available(&mut self) -> bool {
		self.support().is_some()
	}

	// pzr:dev D252 videos are looked up in the installed game only: a mod cannot shadow or add a video
	/// The texture object of the video `name` of the install's video folder, shown as a picture of `view` pixels; the same object for a file asked
	/// for twice while it is open (VD16). None when the name climbs out of the folder, the runtime is off or the file does not open.
	pub fn open_video(
		&mut self,
		install: &Path,
		textures: &mut TextureBook,
		name: &str,
		view: (u32, u32),
	) -> Option<usize> {
		if name.contains(PARENT_PATH) {
			return None;
		}
		if let Some(known) = self.opened.get(name) {
			return *known;
		}
		let path = install.join(VIDEO_FOLDER).join(name);
		let clip = self.support()?.open(&path, view);
		let Some(clip) = clip else {
			self.notes.push(format!("video: cannot open {name}"));
			self.opened.insert(name.to_owned(), None);
			return None;
		};
		let object = textures.register_video(name, view, Arc::new(VideoPicture::new(clip.clone())));
		self.clips.insert(object, clip);
		self.opened.insert(name.to_owned(), Some(object));
		Some(object)
	}

	/// The clip behind a video texture object.
	pub fn clip(
		&self,
		object: usize,
	) -> Option<&VideoClip> {
		self.clips.get(&object)
	}

	/// Closes every open video except the one of the texture object `keep` (the loading screen of a game starts, VD16, and the title video is still
	/// fading out, VD11). Files that failed stay failed.
	pub fn close_all_but(
		&mut self,
		keep: Option<usize>,
	) {
		for (object, clip) in &self.clips {
			if Some(*object) != keep {
				clip.close();
			}
		}
		self.clips.retain(|object, _| Some(*object) == keep);
		self.opened.retain(|_, object| object.is_none() || *object == keep);
	}

	/// Waits until every open video has shown the frame last asked for: for a program that steps a simulated clock and paints each step.
	pub fn settle_all(&self) {
		for clip in self.clips.values() {
			clip.settle();
		}
	}

	/// Closes one video and forgets it, so a later request opens the file again.
	pub fn close(
		&mut self,
		object: usize,
	) {
		if let Some(clip) = self.clips.remove(&object) {
			clip.close();
		}
		self.opened.retain(|_, opened| *opened != Some(object));
	}

	fn support(&mut self) -> Option<&VideoSupport> {
		if matches!(self.support, Support::NotStarted) {
			self.support = self.start();
		}
		match &self.support {
			Support::Running(support) if support.is_available() => Some(support),
			_ => None,
		}
	}

	fn start(&mut self) -> Support {
		let Some(library) = self.library.clone() else {
			self.notes.push("video is off: no Bink library named".to_owned());
			return Support::Off;
		};
		match VideoSupport::start(&library) {
			Ok(support) => {
				self.notes.push(BINK_CREDIT.to_owned());
				Support::Running(support)
			}
			Err(unavailable) => {
				self.notes.push(unavailable.to_string());
				Support::Off
			}
		}
	}
}
