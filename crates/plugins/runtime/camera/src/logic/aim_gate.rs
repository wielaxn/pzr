//! When the right mouse button counts as the aim input (spec camera P3a, player-aiming AIM-A1): only after it has been down for 0.15
//! seconds of real time. A key bound to the aim action counts at once and does not come through here.

/// P3a: the real time the right button must have been down before it aims.
pub const RIGHT_BUTTON_AIM_DELAY_SECONDS: f32 = 0.15;

/// P3a: how long the right button has been down after one more frame of `frame_seconds`. The frame that first sees the button down starts
/// the count at nothing, every later frame adds its time, and a frame that sees the button up forgets the count. `None` is a button that is
/// up.
pub fn advance_right_button_hold(
	hold_seconds: Option<f32>,
	button_down: bool,
	frame_seconds: f32,
) -> Option<f32> {
	if !button_down {
		return None;
	}
	Some(hold_seconds.map_or(0.0, |held| held + frame_seconds))
}

/// P3a: whether a right button held for `hold_seconds` counts as the aim input.
pub fn right_button_aims(hold_seconds: Option<f32>) -> bool {
	hold_seconds.is_some_and(|held| held >= RIGHT_BUTTON_AIM_DELAY_SECONDS)
}

#[cfg(test)]
mod tests {
	use super::*;

	const FRAME: f32 = 1.0 / 60.0;

	/// Presses the button at frame 0 and holds it for `seconds`; the frames at which the button aims.
	fn aiming_frames(seconds: f32) -> Vec<u32> {
		let frames = (seconds / FRAME).round() as u32;
		let mut hold = None;
		let mut aiming = Vec::new();
		for frame in 0..frames {
			hold = advance_right_button_hold(hold, true, FRAME);
			if right_button_aims(hold) {
				aiming.push(frame);
			}
		}
		aiming
	}

	#[test]
	fn a_press_of_a_tenth_of_a_second_never_aims() {
		assert!(aiming_frames(0.1).is_empty());
		assert!(aiming_frames(0.05).is_empty());
	}

	#[test]
	fn a_press_of_two_tenths_aims_from_a_hundred_and_fifty_milliseconds() {
		let aiming = aiming_frames(0.2);
		let first = *aiming.first().expect("it aims");
		let seconds_in = first as f32 * FRAME;
		assert!((seconds_in - 0.15).abs() < 1.5 * FRAME, "first aims at {seconds_in} s");
		assert_eq!(aiming.len() as u32, 12 - first, "and keeps aiming to the end");
	}

	#[test]
	fn the_release_forgets_the_count() {
		let held = (0..8).fold(None, |hold, _| advance_right_button_hold(hold, true, FRAME));
		assert!(held.is_some());
		let released = advance_right_button_hold(held, false, FRAME);
		assert_eq!(released, None);
		assert!(!right_button_aims(released));
		let again = advance_right_button_hold(released, true, FRAME);
		assert_eq!(again, Some(0.0), "a new press counts from nothing");
	}

	/// A slow frame counts its real time: one frame of 0.2 s at 5 Hz carries the button over the delay.
	#[test]
	fn the_count_is_real_time_not_frames() {
		let pressed = advance_right_button_hold(None, true, 0.2);
		assert!(!right_button_aims(pressed), "the frame that first sees the press counts nothing");
		assert!(right_button_aims(advance_right_button_hold(pressed, true, 0.2)));
	}
}
