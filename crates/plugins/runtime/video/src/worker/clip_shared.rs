use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use super::command::Command;
use crate::logic::playback_clock::PlaybackClock;
use crate::types::{ClipFrame, ClipInfo};

/// Nothing wanted: the value `wanted` holds between requests. A wanted frame is stored as its index plus one.
const NOTHING_WANTED: u32 = 0;

/// What the render side and the worker share about one open clip: the frame the clock wants, the frame on show, and the clock.
pub struct ClipShared {
	pub(crate) id: u64,
	pub(crate) info: ClipInfo,
	/// The size of the picture shown: the top left of the frame, cut or padded to this (spec/ui/video.md VD15).
	pub(crate) view: (u32, u32),
	wanted: AtomicU32,
	queued: AtomicBool,
	/// Whether the worker is on a request: from taking it until the picture is published.
	working: AtomicBool,
	closed: AtomicBool,
	frame: Mutex<ClipFrame>,
	clock: Mutex<PlaybackClock>,
	commands: Sender<Command>,
}

impl ClipShared {
	pub(crate) fn new(
		id: u64,
		info: ClipInfo,
		view: (u32, u32),
		commands: Sender<Command>,
	) -> ClipShared {
		let empty = vec![0u8; view.0 as usize * view.1 as usize * 4];
		ClipShared {
			id,
			info,
			view,
			wanted: AtomicU32::new(NOTHING_WANTED),
			queued: AtomicBool::new(false),
			working: AtomicBool::new(false),
			closed: AtomicBool::new(false),
			frame: Mutex::new(ClipFrame {
				revision: 0,
				frame_number: 0,
				pixels: Arc::new(empty),
			}),
			clock: Mutex::new(PlaybackClock::new(&info)),
			commands,
		}
	}

	/// Asks the worker for frame `index` (counted from 0). A request made while another is waiting replaces it: late frames are skipped.
	pub(crate) fn request(
		self: &Arc<Self>,
		index: u32,
	) {
		if self.is_closed() {
			return;
		}
		self.wanted.store(index + 1, Ordering::Release);
		if !self.queued.swap(true, Ordering::AcqRel)
			&& self.commands.send(Command::Show(self.clone())).is_err()
		{
			self.queued.store(false, Ordering::Release);
		}
	}

	/// The frame the worker was asked for last, counted from 0, and the request is taken (the worker calls this when it starts on it).
	pub(crate) fn take_request(&self) -> Option<u32> {
		self.working.store(true, Ordering::Release);
		self.queued.store(false, Ordering::Release);
		match self.wanted.swap(NOTHING_WANTED, Ordering::AcqRel) {
			NOTHING_WANTED => None,
			wanted => Some(wanted - 1),
		}
	}

	/// The worker is done with the request it took.
	pub(crate) fn end_work(&self) {
		self.working.store(false, Ordering::Release);
	}

	/// Whether no request is waiting and none is being worked on.
	pub(crate) fn is_idle(&self) -> bool {
		!self.queued.load(Ordering::Acquire)
			&& !self.working.load(Ordering::Acquire)
			&& self.wanted.load(Ordering::Acquire) == NOTHING_WANTED
	}

	pub(crate) fn is_closed(&self) -> bool {
		self.closed.load(Ordering::Acquire)
	}

	pub(crate) fn mark_closed(&self) {
		self.closed.store(true, Ordering::Release);
	}

	pub(crate) fn clock(&self) -> std::sync::MutexGuard<'_, PlaybackClock> {
		self.clock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
	}

	pub(crate) fn frame(&self) -> std::sync::MutexGuard<'_, ClipFrame> {
		self.frame.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
	}

	pub(crate) fn commands(&self) -> &Sender<Command> {
		&self.commands
	}
}
