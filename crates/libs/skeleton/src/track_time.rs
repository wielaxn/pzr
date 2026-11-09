//! The clock of one playing clip (spec animation-clips AC7).

/// What one update did to a track's time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeAdvance {
	/// The new time position in seconds.
	pub position: f32,
	/// A looping track passed the end and wrapped.
	pub looped: bool,
	/// A track that does not loop reached the end in this update (given once).
	pub finished: bool,
}

/// Moves a track's position by `step` seconds (the frame time times the track's speed). A looping track wraps by remainder; a track
/// that does not loop stops at the duration.
pub fn advance_track_time(position: f32, step: f32, duration: f32, looping: bool) -> TimeAdvance {
	let moved = position + step;
	if duration <= 0.0 || moved < duration {
		return TimeAdvance {
			position: moved.max(0.0),
			looped: false,
			finished: false,
		};
	}
	if looping {
		return TimeAdvance {
			position: moved % duration,
			looped: true,
			finished: false,
		};
	}
	TimeAdvance {
		position: duration,
		looped: false,
		finished: position < duration,
	}
}

/// The time at which a clip is sampled: a reversed track samples at `duration - position`.
pub fn sample_time(position: f32, duration: f32, reversed: bool) -> f32 {
	if reversed {
		duration - position
	} else {
		position
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_looping_track_wraps_by_remainder() {
		let t = advance_track_time(0.6, 0.2, 0.6667, true);
		assert!(t.looped && !t.finished);
		assert!((t.position - (0.8 % 0.6667)).abs() < 1e-6);
	}

	#[test]
	fn a_track_that_does_not_loop_finishes_once() {
		let first = advance_track_time(0.5, 0.3, 0.6667, false);
		assert!(first.finished);
		assert_eq!(first.position, 0.6667);
		assert!(!advance_track_time(first.position, 0.1, 0.6667, false).finished);
	}

	#[test]
	fn reversed_tracks_sample_from_the_end() {
		assert!((sample_time(0.2, 1.0, true) - 0.8).abs() < 1e-6);
		assert_eq!(sample_time(0.2, 1.0, false), 0.2);
	}
}
