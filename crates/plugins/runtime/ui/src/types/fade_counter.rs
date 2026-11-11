use crate::logic::draw::cut::cut;

/// The frames a second the fade lengths are counted at: the frame cap of the options (spec/ui/scaling.md S12, windows-and-widgets W10).
pub const FRAME_LOCK_FPS: f64 = 60.0;
/// The update ticks a second of fade takes at 30 frames a second; a higher frame cap lengthens it in proportion (W10).
const TICKS_PER_SECOND_AT_30: f64 = 30.0;

/// One fade to black: a counter that falls by one at every interface update and the length it started from (spec/ui/windows-and-widgets.md W10,
/// W12, spec/ui/render-stage.md G11).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FadeCounter {
	pub time: i32,
	pub max: i32,
	pub fading_out: bool,
	/// Whether the overlay is drawn before the interface (under it) instead of after (over it).
	pub before_interface: bool,
}

impl FadeCounter {
	/// A counter that has not been started: `time` and `max` as the manager begins with.
	pub const fn resting(
		time: i32,
		max: i32,
	) -> FadeCounter {
		FadeCounter {
			time,
			max,
			fading_out: false,
			before_interface: false,
		}
	}

	/// `FadeIn(seconds)` or `FadeOut(seconds)`: the length is `cut(seconds * 30 * (frame lock / 30))` ticks and the counter starts full.
	pub fn start(
		&mut self,
		seconds: f64,
		fading_out: bool,
	) {
		self.max =
			cut(seconds * TICKS_PER_SECOND_AT_30 * (FRAME_LOCK_FPS / TICKS_PER_SECOND_AT_30));
		self.time = self.max;
		self.fading_out = fading_out;
	}

	/// One interface update: the counter falls by one. The global counter stops at 0.
	pub fn tick(
		&mut self,
		floor_at_zero: bool,
	) {
		self.time -= 1;
		if floor_at_zero {
			self.time = self.time.max(0);
		}
	}

	/// The alpha of the black overlay: `time / max`, one minus that while fading out, limited to 0..1. A length of 0 gives none.
	pub fn alpha(&self) -> Option<f64> {
		if self.max == 0 {
			return None;
		}
		let remaining = f64::from(self.time) / f64::from(self.max);
		let alpha = if self.fading_out {
			1.0 - remaining
		} else {
			remaining
		};
		Some(alpha.clamp(0.0, 1.0))
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// W10 as measured at a frame lock of 60: `FadeOut(1)` has a length of 60, `FadeIn(0.5)` 30 and `FadeIn(1.9)` 114.
	#[test]
	fn a_fade_is_counted_in_ticks_at_the_frame_lock() {
		let mut fade = FadeCounter::resting(180, 180);
		fade.start(1.0, true);
		assert_eq!((fade.max, fade.time), (60, 60));
		fade.start(0.5, false);
		assert_eq!(fade.max, 30);
		fade.start(1.9, false);
		assert_eq!(fade.max, 114);
	}

	#[test]
	fn the_alpha_falls_with_the_counter_and_rises_when_fading_out() {
		let mut fade = FadeCounter::resting(180, 180);
		assert_eq!(fade.alpha(), Some(1.0));
		fade.start(1.0, false);
		for _ in 0..30 {
			fade.tick(true);
		}
		assert_eq!(fade.alpha(), Some(0.5));
		fade.start(1.0, true);
		for _ in 0..15 {
			fade.tick(true);
		}
		assert_eq!(fade.alpha(), Some(0.25));
	}

	#[test]
	fn the_global_counter_stops_at_zero_and_a_player_counter_goes_below() {
		let mut global = FadeCounter::resting(1, 10);
		let mut player = FadeCounter::resting(1, 10);
		global.tick(true);
		global.tick(true);
		player.tick(false);
		player.tick(false);
		assert_eq!((global.time, player.time), (0, -1));
		assert_eq!(player.alpha(), Some(0.0));
	}

	#[test]
	fn a_length_of_zero_gives_no_alpha() {
		assert_eq!(FadeCounter::resting(0, 0).alpha(), None);
	}
}
