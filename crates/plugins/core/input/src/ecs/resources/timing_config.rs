//! How long a press may be to count as a tap, and how long to count as a hold.

/// The global limits of the gestures; a mapping may carry its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceInputTimingConfig {
	/// Longest press, in milliseconds, that still counts as a tap.
	pub max_tap_duration_ms: u32,
	/// Shortest press, in milliseconds, that counts as a hold.
	pub min_hold_duration_ms: u32,
	/// Longest wait, in milliseconds, between the release of one tap and the press of the next for a double tap.
	pub max_double_tap_interval_ms: u32,
}

impl Default for ResourceInputTimingConfig {
	fn default() -> Self {
		ResourceInputTimingConfig {
			max_tap_duration_ms: 200,
			min_hold_duration_ms: 300,
			max_double_tap_interval_ms: 300,
		}
	}
}
