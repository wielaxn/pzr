use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Sender, channel, sync_channel};
use std::thread::JoinHandle;

use crate::logic::container_header::read_container_header;
use crate::logic::library_identity::{LibraryIdentity, identify};
use crate::sys::BinkLibrary;
use crate::video_clip::VideoClip;
use crate::worker::{ClipShared, Command, Worker};

/// Why video is off for the run: one log line says which (spec/ui/video.md VD3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VideoUnavailable {
	/// There is no file at the library's path.
	LibraryMissing(String),
	/// The file could not be opened as a library, or lacks one of the functions.
	LoadFailed(String),
}

impl std::fmt::Display for VideoUnavailable {
	fn fmt(
		&self,
		formatter: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		match self {
			VideoUnavailable::LibraryMissing(path) => {
				write!(formatter, "video is off: the Bink library {path} is missing")
			}
			VideoUnavailable::LoadFailed(why) => write!(formatter, "video is off: {why}"),
		}
	}
}

/// The loaded Bink runtime and the worker thread that owns every open video (spec/ui/video.md VD2, VD10). Dropping it stops the worker and closes
/// every handle.
pub struct VideoSupport {
	commands: Sender<Command>,
	worker: Option<JoinHandle<()>>,
	available: Arc<AtomicBool>,
	identity: LibraryIdentity,
	next_clip: AtomicU64,
}

impl VideoSupport {
	/// Loads the runtime at `library_path` and starts the worker. The file is read once for its identity (size and SHA-256), then opened by path.
	pub fn start(library_path: &Path) -> Result<VideoSupport, VideoUnavailable> {
		let bytes = std::fs::read(library_path)
			.map_err(|_| VideoUnavailable::LibraryMissing(library_path.display().to_string()))?;
		let identity = identify(&bytes);
		drop(bytes);
		let library = BinkLibrary::load(library_path)
			.map_err(|error| VideoUnavailable::LoadFailed(error.to_string()))?;
		let available = Arc::new(AtomicBool::new(true));
		let (commands, inbox) = channel();
		let worker_available = available.clone();
		let thread = std::thread::Builder::new()
			.name("video".to_owned())
			.spawn(move || Worker::new(library, identity, worker_available).run(inbox))
			.map_err(|error| {
				VideoUnavailable::LoadFailed(format!("cannot start the video thread: {error}"))
			})?;
		Ok(VideoSupport {
			commands,
			worker: Some(thread),
			available,
			identity,
			next_clip: AtomicU64::new(0),
		})
	}

	/// Whether the library is the pinned build's file.
	pub fn identity(&self) -> LibraryIdentity {
		self.identity
	}

	/// Whether video still works: false once a library that is not the pinned build's disagreed with a file's header.
	pub fn is_available(&self) -> bool {
		self.available.load(Ordering::Acquire)
	}

	/// Opens a video file for a picture of `view` pixels (the top left of each frame, cut or padded: spec/ui/video.md VD15). None when the file
	/// is not a Bink file, the library refuses it or disagrees with its header (VD5, VD7).
	pub fn open(
		&self,
		path: &Path,
		view: (u32, u32),
	) -> Option<VideoClip> {
		let info = read_container_header(path).filter(|info| info.is_playable())?;
		let id = self.next_clip.fetch_add(1, Ordering::Relaxed);
		let clip = Arc::new(ClipShared::new(id, info, view, self.commands.clone()));
		let (reply, answer) = sync_channel(1);
		self.commands
			.send(Command::Open {
				path: path.to_path_buf(),
				clip: clip.clone(),
				reply,
			})
			.ok()?;
		answer.recv().ok()?.then(|| VideoClip::from_shared(clip))
	}
}

impl Drop for VideoSupport {
	fn drop(&mut self) {
		let _ = self.commands.send(Command::Stop);
		if let Some(worker) = self.worker.take() {
			let _ = worker.join();
		}
	}
}
