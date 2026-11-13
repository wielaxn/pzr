use std::sync::Arc;

use super::clip_shared::ClipShared;
use crate::logic::walk_plan::{Walk, plan_walk};
use crate::sys::BinkVideo;

const BYTES_PER_PIXEL: usize = 4;

/// A clip the worker holds open: the library's handle, the buffer a frame is copied into, and the picture of the frame before.
pub struct OpenClip {
	pub shared: Arc<ClipShared>,
	video: BinkVideo,
	full_frame: Vec<u8>,
	/// The pixels the clip showed before the last picture, taken back to be written into again once the drawer let go of them.
	spare: Option<Arc<Vec<u8>>>,
}

impl OpenClip {
	pub fn new(
		shared: Arc<ClipShared>,
		video: BinkVideo,
	) -> OpenClip {
		let size = shared.info.width as usize * shared.info.height as usize * BYTES_PER_PIXEL;
		OpenClip {
			shared,
			video,
			full_frame: vec![0; size],
			spare: None,
		}
	}

	/// Brings the picture to the frame last asked for, decoding every frame on the way (a frame skipped without decoding leaves the picture wrong).
	pub fn show_requested_frame(&mut self) {
		let Some(index) = self.shared.take_request() else {
			return;
		};
		let target = index % self.shared.info.frame_count + 1;
		if self.shared.frame().frame_number == target {
			return;
		}
		self.walk_to(target);
		if self.video.copy_rgba(&mut self.full_frame) {
			self.publish(target);
		}
	}

	fn walk_to(
		&mut self,
		target: u32,
	) {
		let count = self.shared.info.frame_count;
		if let Walk::FromStart {
			..
		} = plan_walk(count, self.video.info().frame, target)
		{
			self.video.seek(1);
		}
		for _ in 0..=count {
			let info = self.video.info();
			if !info.is_decoded() {
				self.video.decode();
			}
			if info.frame == target {
				return;
			}
			self.video.next_frame();
		}
	}

	fn publish(
		&mut self,
		frame_number: u32,
	) {
		let (view_width, view_height) = (self.shared.view.0 as usize, self.shared.view.1 as usize);
		let mut pixels = self.take_buffer(view_width * view_height * BYTES_PER_PIXEL);
		self.cut_view(&mut pixels, view_width, view_height);
		let mut shown = self.shared.frame();
		shown.revision += 1;
		shown.frame_number = frame_number;
		self.spare = Some(std::mem::replace(&mut shown.pixels, Arc::new(pixels)));
	}

	/// A buffer of `length` bytes: the one the drawer has let go of when there is one, else a new one.
	fn take_buffer(
		&mut self,
		length: usize,
	) -> Vec<u8> {
		let reused = self.spare.take().and_then(|spare| Arc::try_unwrap(spare).ok());
		match reused {
			Some(mut buffer) if buffer.len() == length => {
				buffer.fill(0);
				buffer
			}
			_ => vec![0; length],
		}
	}

	/// Copies the top left `view_width` by `view_height` of the full frame: rows and columns beyond are cut, and a view larger than the frame is
	/// left transparent where the frame ends (spec/ui/video.md VD15).
	fn cut_view(
		&self,
		pixels: &mut [u8],
		view_width: usize,
		view_height: usize,
	) {
		let frame_width = self.shared.info.width as usize;
		let frame_height = self.shared.info.height as usize;
		let copied_width = view_width.min(frame_width) * BYTES_PER_PIXEL;
		for row in 0..view_height.min(frame_height) {
			let source = row * frame_width * BYTES_PER_PIXEL;
			let target = row * view_width * BYTES_PER_PIXEL;
			pixels[target..target + copied_width]
				.copy_from_slice(&self.full_frame[source..source + copied_width]);
		}
	}
}
