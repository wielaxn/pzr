use std::sync::Arc;

use crate::types::{ClipFrame, ClipInfo};
use crate::worker::{ClipShared, Command};

/// The longest [`VideoClip::settle`] waits.
const SETTLE_LIMIT: std::time::Duration = std::time::Duration::from_secs(5);

/// One open video, as the render side sees it. Clones share the one clip. The picture is decoded on the worker thread; this side asks for frames by
/// the clock and reads the finished picture.
#[derive(Clone)]
pub struct VideoClip {
	shared: Arc<ClipShared>,
}

impl std::fmt::Debug for VideoClip {
	fn fmt(
		&self,
		formatter: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		formatter
			.debug_struct("VideoClip")
			.field("info", &self.shared.info)
			.field("view", &self.shared.view)
			.finish()
	}
}

impl VideoClip {
	pub(crate) fn from_shared(shared: Arc<ClipShared>) -> VideoClip {
		VideoClip {
			shared,
		}
	}

	/// The file's size, length and rate.
	pub fn info(&self) -> ClipInfo {
		self.shared.info
	}

	/// The size of the picture shown: the top left of the frame, cut or padded to this (spec/ui/video.md VD15).
	pub fn view_size(&self) -> (u32, u32) {
		self.shared.view
	}

	/// A draw at `now_seconds` (any steady clock): asks for the frame the clock gives (VD12 to VD14), unless the clip is closed.
	pub fn tick(
		&self,
		now_seconds: f64,
	) {
		let index = self.shared.clock().frame_at(now_seconds);
		self.shared.request(index);
	}

	/// Asks for frame `index`, counted from 0, whatever the clock says (a tool or a test that steps through a file).
	pub fn show_frame(
		&self,
		index: u32,
	) {
		self.shared.request(index);
	}

	/// The picture on show now.
	pub fn current_frame(&self) -> ClipFrame {
		self.shared.frame().clone()
	}

	/// Waits until the worker has shown every frame asked for so far (at most `SETTLE_LIMIT`). For a program that steps a simulated clock and
	/// paints each step, so the picture it paints is the frame of that step; a window client does not wait.
	pub fn settle(&self) {
		let started = std::time::Instant::now();
		while !self.shared.is_idle() && started.elapsed() < SETTLE_LIMIT {
			std::thread::sleep(std::time::Duration::from_micros(50));
		}
	}

	/// Whether the clip was closed.
	pub fn is_closed(&self) -> bool {
		self.shared.is_closed()
	}

	/// Closes the clip: the handle is released and the picture dropped. Later requests do nothing.
	pub fn close(&self) {
		if self.shared.is_closed() {
			return;
		}
		self.shared.mark_closed();
		{
			let mut frame = self.shared.frame();
			frame.revision += 1;
			frame.pixels = Arc::new(Vec::new());
		}
		let _ = self.shared.commands().send(Command::Close(self.shared.clone()));
	}
}
