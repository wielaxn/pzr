//! The clock of the tree fade (`spec/render/tree-fade.md` TF8): every request the scene thread serves is one drawn frame, and a tree steps `0.045 x m`
//! in it, `m` being the 30-frame multiplier of the time that frame stands for.

use std::time::{Duration, Instant};

/// The longest gap between two served requests that still counts as time in which trees were stepping: after a stall the trees do not jump (the
/// game smooths its frame time). A longer gap is a pause in which nothing was drawn and no tree was fading.
const LONGEST_FRAME: Duration = Duration::from_millis(100);
/// The 30-frame multiplier of a client frame that lasted `seconds` is 30 times that (the client does not smooth it: `time/frame-time-multiplier.md`
/// M3, which `pz-time` implements as `FrameTimeMultiplier::of_update_lasting`; the window crate may not depend on `pz-time`).
const UPDATES_PER_SECOND_OF_A_MULTIPLIER_OF_ONE: f64 = 30.0;
/// The longest time a frame after a pause stands for: the frame of the stock's default cap of 60 a second (TF8 measured the multiplier 0.5 there).
pub const FRAME_AT_THE_DEFAULT_RATE: Duration = Duration::from_micros(16_667);

/// The number of the frame being drawn and when the last one was.
#[derive(Debug, Default)]
pub struct FadeClock {
	frame: u64,
	last: Option<Instant>,
}

impl FadeClock {
	/// The next frame at `now`: its number and multiplier. `own_frame` is the time of the main thread's pass that asked for it. Frames served in a
	/// stream count the time since the one before, so a fade runs at the same speed whatever the rate they are served at. The first frame after a
	/// pause of [`LONGEST_FRAME`] or more, and the very first, stand for their own frame alone: that is the step the stock takes in the frame in
	/// which a tree starts to fade (a pause would give it 0.135 and more at once).
	pub fn tick_at(
		&mut self,
		now: Instant,
		own_frame: Duration,
	) -> (u64, f32) {
		// pzr:dev D239 the first frame after a pause of 100 ms or more stands for one frame of the main thread's pass, not for the pause: a step per served request would otherwise take 0.135 at once
		let counted = match self.last.map(|last| now.saturating_duration_since(last)) {
			Some(since_last) if since_last < LONGEST_FRAME => since_last,
			_ => own_frame.min(FRAME_AT_THE_DEFAULT_RATE),
		};
		self.last = Some(now);
		self.frame += 1;
		(self.frame, (UPDATES_PER_SECOND_OF_A_MULTIPLIER_OF_ONE * counted.as_secs_f64()) as f32)
	}

	/// [`FadeClock::tick_at`] now.
	pub fn tick(
		&mut self,
		own_frame: Duration,
	) -> (u64, f32) {
		self.tick_at(Instant::now(), own_frame)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The fade step of TF8 at the multiplier `m`.
	fn step(m: f32) -> f32 {
		0.045 * m
	}

	const FRAME_AT_165_HZ: Duration = Duration::from_micros(6_060);

	/// After a pause the first step is one frame's step, not the step of the whole pause (0.135 after 100 ms).
	#[test]
	fn the_first_step_after_a_pause_is_one_frame_whatever_the_pause() {
		let start = Instant::now();
		let mut clock = FadeClock::default();
		clock.tick_at(start, FRAME_AT_165_HZ);
		for pause_ms in [100, 150, 500, 5_000] {
			let mut clock = FadeClock::default();
			clock.tick_at(start, FRAME_AT_165_HZ);
			let (_, m) = clock.tick_at(start + Duration::from_millis(pause_ms), FRAME_AT_165_HZ);
			assert!(
				(step(m) - 0.045 * 30.0 * 0.00606).abs() < 1e-4,
				"after {pause_ms} ms: step {}",
				step(m)
			);
			assert!(step(m) < 0.03);
		}
	}

	/// A frame of a very long pass (a window that waited) stands for no more than a frame of the default rate.
	#[test]
	fn a_slow_pass_stands_for_no_more_than_the_default_frame() {
		let mut clock = FadeClock::default();
		let (_, m) = clock.tick_at(Instant::now(), Duration::from_secs(2));
		assert!((m - 0.5).abs() < 1e-3);
	}

	/// Served in a stream (here every 12 ms, two passes at 165 Hz), the steps add up to the stock's rate: 1.35 a second, so 0.70 s moves 0.945, a
	/// fade from 1 to 0.05 within one step.
	#[test]
	fn a_stream_of_frames_fades_at_the_stock_rate() {
		let start = Instant::now();
		let mut clock = FadeClock::default();
		clock.tick_at(start - Duration::from_secs(1), FRAME_AT_165_HZ);
		let mut moved = 0.0;
		for frame in 0..=58 {
			let (_, m) = clock.tick_at(start + Duration::from_millis(12 * frame), FRAME_AT_165_HZ);
			moved += step(m);
		}
		let expected = 1.35 * 0.708;
		assert!((moved - expected).abs() < 0.03, "moved {moved}, expected {expected}");
		assert!((1.0_f32 - moved.min(0.95) - 0.05).abs() < 0.03);
	}

	/// The numbers of the frames count up.
	#[test]
	fn the_frames_are_numbered_in_order() {
		let mut clock = FadeClock::default();
		let now = Instant::now();
		assert_eq!(clock.tick_at(now, FRAME_AT_165_HZ).0, 1);
		assert_eq!(clock.tick_at(now, FRAME_AT_165_HZ).0, 2);
	}
}
