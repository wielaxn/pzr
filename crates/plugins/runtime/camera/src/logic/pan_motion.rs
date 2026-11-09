//! How the pan state moves toward its target and back to the centre (spec `camera.pan.integer.001`, `camera.pan.aim.001`,
//! `camera.pan.clock.001`, rules P2 and P3 of `spec/render/camera.md`).
//!
//! The pan keeps a fractional state per axis; the value every consumer gets is its integer part toward zero.

pub use crate::types::pan_clock::PanClock;
pub use crate::types::pan_clock_kind::PanClockKind;
pub use crate::types::pan_state::PanState;

/// P3: the pan covers this fraction of the remaining distance per update, per unit of zoom and per second of the update's length. The
/// approach is exponential and never passes the target.
pub const APPROACH_RATE_PER_ZOOM_SECOND: f32 = 0.6875;
/// P2: the return to the centre covers this fraction of the remaining distance per second of the update's length, at any zoom.
pub const RETURN_RATE_PER_SECOND: f32 = 6.875;
/// P3: the length of the very first update of a camera in seconds, when no earlier update gives one.
pub const FIRST_UPDATE_SECONDS: f32 = 1.0 / 110.0;

/// P3: the fraction of the remaining distance an approach covers in an update of `seconds` at the shown zoom.
pub fn approach_fraction(
	zoom: f32,
	seconds: f32,
) -> f32 {
	// pzr:dev D059 the fraction is capped at 1 so a stall of a second or more cannot throw the pan past its target; the stock's cap is not observed (no frame that long was measured)
	(APPROACH_RATE_PER_ZOOM_SECOND * zoom * seconds).clamp(0.0, 1.0)
}

/// P2: the fraction of the remaining distance a return to the centre covers in an update of `seconds`, capped at 1 (D059, as above).
pub fn return_fraction(seconds: f32) -> f32 {
	(RETURN_RATE_PER_SECOND * seconds).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// Oracle `check_pan.py` approach rates: the fraction per frame is `0.6875 * zoom * dt` (0.00572 at zoom 0.5 and 60 Hz).
	#[test]
	fn the_approach_fraction_grows_with_zoom_and_frame_time() {
		let frame = 1.0 / 60.0;
		assert!((approach_fraction(0.5, frame) - 0.00572).abs() < 1e-4);
		assert!((approach_fraction(1.5, frame) - 0.01718).abs() < 1e-4);
		assert!((approach_fraction(1.0, 1.0 / 144.0) - 0.00477).abs() < 1e-4);
		assert!((approach_fraction(1.0, 1.0 / 30.0) - 0.02292).abs() < 1e-4);
	}

	/// Oracle return rates: 0.1151 per frame at 60 Hz (the model 6.875 dt is 0.1146; the small excess is the integer truncation).
	#[test]
	fn the_return_fraction_is_independent_of_zoom() {
		assert!((return_fraction(1.0 / 60.0) - 0.11458).abs() < 1e-4);
		assert!((return_fraction(1.0 / 144.0) - 0.04774).abs() < 1e-4);
	}

	#[test]
	fn the_approach_is_exponential_and_never_passes_the_target() {
		let mut pan = PanState::default();
		let fraction = approach_fraction(1.0, 1.0 / 60.0);
		let mut last = 0.0;
		for _ in 0..2000 {
			pan.approach((1294.9, 0.0), fraction);
			assert!(pan.x >= last && pan.x <= 1294.9);
			last = pan.x;
		}
		assert!((pan.x - 1294.9).abs() < 1.0);
	}

	/// A stall of seconds must not overshoot.
	#[test]
	fn a_long_update_lands_on_the_target_at_most() {
		let mut pan = PanState::default();
		pan.approach((100.0, -50.0), approach_fraction(2.5, 2.0));
		assert_eq!((pan.x, pan.y), (100.0, -50.0));
	}

	#[test]
	fn the_vehicle_approach_moves_a_fixed_length_by_integer_parts() {
		let mut pan = PanState::default();
		pan.approach_at_speed((300.0, 0.0), 103.125);
		assert_eq!((pan.x, pan.y), (103.0, 0.0));
		pan.approach_at_speed((120.0, 0.0), 103.125);
		assert_eq!(pan.x, 120.0, "closer than one step lands on the target");
	}

	#[test]
	fn the_return_lands_on_the_centre_once_closer_than_a_thousandth() {
		let mut pan = PanState {
			x: 0.0015,
			y: -0.002,
		};
		pan.return_toward_centre(0.5);
		assert_eq!((pan.x, pan.y), (0.0, -0.001));
		pan.return_toward_centre(0.5);
		assert_eq!(pan.y, 0.0);
		assert!(!pan.is_off_centre());
	}

	/// P2: the shown pan is the integer part toward zero.
	#[test]
	fn the_shown_pan_is_cut_toward_zero() {
		let pan = PanState {
			x: 12.9,
			y: -12.9,
		};
		assert_eq!(pan.shown(), (12, -12));
	}

	/// P3: at 144 Hz the whole-millisecond clock alternates between 6 and 7 ms; the first update counts 1/110 s; two updates inside one
	/// millisecond give nothing.
	#[test]
	fn the_whole_millisecond_clock_steps_by_the_wall_clock() {
		let mut clock = PanClock::default();
		let kind = PanClockKind::WholeMilliseconds;
		assert_eq!(clock.update_seconds(kind, 1000.2, 0.007), FIRST_UPDATE_SECONDS);
		assert_eq!(clock.update_seconds(kind, 1006.9, 0.007), 0.006);
		assert_eq!(clock.update_seconds(kind, 1013.1, 0.007), 0.007);
		assert_eq!(clock.update_seconds(kind, 1013.8, 0.0007), 0.0);
	}

	#[test]
	fn the_exact_clock_uses_the_frame_time() {
		let mut clock = PanClock::default();
		let kind = PanClockKind::ExactFrameTime;
		assert_eq!(clock.update_seconds(kind, 5.0, 0.0069), 0.0069);
		assert_eq!(clock.update_seconds(kind, 12.0, 0.0071), 0.0071);
	}
}
