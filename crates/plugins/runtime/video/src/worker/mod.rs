//! The worker thread: the one thread that opens, decodes and closes every handle (spec/ui/video.md VD10). The render side sends it commands and
//! reads finished pictures from each clip's shared frame.

mod clip_shared;
mod command;
mod open_clip;

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;

pub use clip_shared::ClipShared;
pub use command::Command;
use open_clip::OpenClip;

use crate::logic::library_identity::LibraryIdentity;
use crate::sys::BinkLibrary;
use crate::types::ClipInfo;

/// What the worker keeps while it runs.
pub struct Worker {
	library: BinkLibrary,
	identity: LibraryIdentity,
	available: Arc<AtomicBool>,
	clips: HashMap<u64, OpenClip>,
}

impl Worker {
	pub fn new(
		library: BinkLibrary,
		identity: LibraryIdentity,
		available: Arc<AtomicBool>,
	) -> Worker {
		Worker {
			library,
			identity,
			available,
			clips: HashMap::new(),
		}
	}

	/// Handles commands until `Stop` or until every sender is gone.
	pub fn run(
		mut self,
		commands: Receiver<Command>,
	) {
		while let Ok(command) = commands.recv() {
			match command {
				Command::Open {
					path,
					clip,
					reply,
				} => {
					let _ = reply.send(self.open(&path, clip));
				}
				Command::Show(shared) => {
					if let Some(clip) = self.clips.get_mut(&shared.id) {
						clip.show_requested_frame();
					}
					shared.end_work();
				}
				Command::Close(shared) => {
					self.clips.remove(&shared.id);
				}
				Command::Stop => break,
			}
		}
	}

	fn open(
		&mut self,
		path: &std::path::Path,
		clip: Arc<ClipShared>,
	) -> bool {
		if !self.available.load(Ordering::Acquire) {
			return false;
		}
		let Some(video) = self.library.open(path) else {
			return false;
		};
		if !self.agrees_with_header(&video, &clip.info) {
			return false;
		}
		self.clips.insert(clip.id, OpenClip::new(clip, video));
		true
	}

	/// The library's block must say what the file's header says (spec/ui/video.md VD5, VD7). From a library that is not the pinned build's, one
	/// disagreement turns video off for the run (VD3a).
	fn agrees_with_header(
		&self,
		video: &crate::sys::BinkVideo,
		expected: &ClipInfo,
	) -> bool {
		let block = video.info();
		let agrees = block.width == expected.width
			&& block.height == expected.height
			&& block.frame_count == expected.frame_count
			&& block.rate_numerator == expected.rate_numerator
			&& block.rate_denominator == expected.rate_denominator;
		if !agrees && self.identity == LibraryIdentity::Unknown {
			self.available.store(false, Ordering::Release);
		}
		agrees
	}
}
