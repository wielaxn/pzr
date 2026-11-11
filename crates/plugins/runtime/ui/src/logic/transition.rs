//! The hover fade clock (`UITransition`): spec/ui/windows-and-widgets.md W14.

use crate::types::transition::{FADE_IN_MS, FADE_OUT_MS, SHORTEST_FADE_MS, Transition};

impl Transition {
	/// Starts a fade of `duration_ms` (at least 1) in the given direction, keeping the fraction reached so far: the elapsed time is 0 when the
	/// fraction was complete, else the time that gives the same fraction in the new direction.
	pub fn init(
		&mut self,
		duration_ms: f64,
		fade_out: bool,
	) {
		let duration = duration_ms.max(SHORTEST_FADE_MS);
		self.elapsed_ms = if self.fraction_now >= 1.0 {
			0.0
		} else if fade_out != self.fading_out {
			(1.0 - self.fraction_now) * duration
		} else {
			self.fraction_now * duration
		};
		self.duration_ms = duration;
		self.fading_out = fade_out;
	}

	/// The Lua's once-per-draw update. `now_ms` is the clock; `frame_ms` the time since the manager's last render.
	pub fn update(
		&mut self,
		now_ms: f64,
		frame_ms: f64,
	) {
		if !self.ignore_update_time && now_ms - self.last_update_ms > self.duration_ms {
			self.elapsed_ms = self.duration_ms;
		}
		self.last_update_ms = now_ms;
		self.fraction_now = self.elapsed_ms / self.duration_ms;
		self.elapsed_ms = (self.elapsed_ms + frame_ms).min(self.duration_ms);
	}

	/// The blend factor: the fraction, or one minus it when fading out.
	pub fn fraction(&self) -> f64 {
		if self.fading_out {
			1.0 - self.fraction_now
		} else {
			self.fraction_now
		}
	}

	/// `setFadeIn(true)` turns a fade-out into a fade-in of 100 ms; `setFadeIn(false)` turns a fade-in into a fade-out of 200 ms. A fade
	/// that already runs the asked way is left alone.
	pub fn set_fade_in(
		&mut self,
		fade_in: bool,
	) {
		if fade_in && self.fading_out {
			self.init(FADE_IN_MS, false);
		} else if !fade_in && !self.fading_out {
			self.init(FADE_OUT_MS, true);
		}
	}

	/// Sets the elapsed time to 0.
	pub fn reset(&mut self) {
		self.elapsed_ms = 0.0;
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_fresh_transition_fades_in_over_a_hundred_milliseconds_from_nothing() {
		let transition = Transition::default();
		assert_eq!(
			(transition.duration_ms, transition.elapsed_ms, transition.fading_out),
			(100.0, 0.0, false)
		);
		assert_eq!(transition.fraction(), 0.0);
	}

	#[test]
	fn updating_each_frame_raises_the_fraction_until_the_duration_is_used() {
		let mut transition = Transition {
			ignore_update_time: true,
			..Transition::default()
		};
		let fractions: Vec<f64> = (0..4)
			.map(|frame| {
				transition.update(f64::from(frame) * 40.0, 40.0);
				transition.fraction()
			})
			.collect();
		assert_eq!(fractions, [0.0, 0.4, 0.8, 1.0]);
	}

	#[test]
	fn a_late_update_completes_the_fade_at_once() {
		let mut transition = Transition::default();
		transition.update(10_000.0, 16.0);
		assert_eq!(transition.fraction(), 1.0);
	}

	#[test]
	fn turning_around_keeps_the_fraction_reached() {
		let mut transition = Transition {
			ignore_update_time: true,
			..Transition::default()
		};
		transition.update(0.0, 40.0);
		transition.update(40.0, 40.0);
		assert_eq!(transition.fraction(), 0.4);
		transition.set_fade_in(false);
		assert!(transition.fading_out && transition.duration_ms == 200.0);
		assert_eq!(transition.elapsed_ms, 0.6 * 200.0);
		transition.set_fade_in(false);
		assert_eq!(transition.elapsed_ms, 0.6 * 200.0, "the same direction again changes nothing");
	}
}
