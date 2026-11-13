//! Which frame a video shows when (spec/ui/video.md VD12 to VD14): the file's rate on the wall clock, from the first draw, running only while the
//! video is drawn.

use crate::types::ClipInfo;

/// When no draw happened for longer than this, the video resumes from the frame it stopped at instead of following the clock (VD14: measured for
/// a gap of 8 s; the threshold is ours, not measured).
// pzr:dev D251 a gap in drawing longer than one second resumes the video where it stopped; the stock's rule for short gaps is not measured
pub const RESUME_AFTER_GAP_SECONDS: f64 = 1.0;

/// The place the count of frames started from: the time and the frame.
#[derive(Clone, Copy, Debug)]
struct Anchor {
	seconds: f64,
	frame: u32,
}

/// The clock of one video: call [`PlaybackClock::frame_at`] at every draw.
#[derive(Clone, Debug)]
pub struct PlaybackClock {
	frames_per_second: f64,
	frame_count: u32,
	anchor: Option<Anchor>,
	last_draw_seconds: f64,
	last_frame: u32,
}

impl PlaybackClock {
	/// A clock for a video with this rate and length; it starts at the first draw.
	pub fn new(info: &ClipInfo) -> PlaybackClock {
		PlaybackClock {
			frames_per_second: info.frames_per_second(),
			frame_count: info.frame_count.max(1),
			anchor: None,
			last_draw_seconds: 0.0,
			last_frame: 0,
		}
	}

	/// The frame to show at a draw at `now_seconds`, counted from 0. The first draw shows frame 0; later draws follow the rate, wrapping at the
	/// end; after a long gap the count restarts from the frame shown last.
	pub fn frame_at(
		&mut self,
		now_seconds: f64,
	) -> u32 {
		let anchor = match self.anchor {
			Some(anchor) if now_seconds - self.last_draw_seconds <= RESUME_AFTER_GAP_SECONDS => {
				anchor
			}
			_ => Anchor {
				seconds: now_seconds,
				frame: self.last_frame,
			},
		};
		self.anchor = Some(anchor);
		let elapsed = (now_seconds - anchor.seconds).max(0.0);
		let advanced = (self.frames_per_second * elapsed).floor() as u64;
		let frame = ((u64::from(anchor.frame) + advanced) % u64::from(self.frame_count)) as u32;
		self.last_draw_seconds = now_seconds;
		self.last_frame = frame;
		frame
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn clock() -> PlaybackClock {
		PlaybackClock::new(&ClipInfo {
			width: 1920,
			height: 1080,
			frame_count: 1800,
			rate_numerator: 60,
			rate_denominator: 1,
		})
	}

	#[test]
	fn the_first_draw_shows_frame_zero_and_then_follows_the_rate() {
		let mut clock = clock();
		assert_eq!(clock.frame_at(10.0), 0);
		assert_eq!(clock.frame_at(10.5), 30);
		assert_eq!(clock.frame_at(11.0), 60);
	}

	#[test]
	fn the_video_wraps_at_its_end() {
		let mut clock = clock();
		clock.frame_at(0.0);
		let mut seconds = 0.0;
		while seconds < 29.9 {
			seconds += 0.5;
			clock.frame_at(seconds);
		}
		assert_eq!(clock.frame_at(30.0), 0);
		assert_eq!(clock.frame_at(30.5), 30);
	}

	#[test]
	fn a_long_gap_resumes_where_it_stopped() {
		let mut clock = clock();
		clock.frame_at(0.0);
		assert_eq!(clock.frame_at(0.5), 30);
		assert_eq!(clock.frame_at(8.5), 30);
		assert_eq!(clock.frame_at(9.0), 60);
	}

	#[test]
	fn a_short_gap_follows_the_clock() {
		let mut clock = clock();
		clock.frame_at(0.0);
		clock.frame_at(0.1);
		assert_eq!(clock.frame_at(0.9), 54);
	}
}
