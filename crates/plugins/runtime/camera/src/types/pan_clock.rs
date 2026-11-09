//! What the pan rates remember of the clock between updates.

use crate::logic::pan_motion::FIRST_UPDATE_SECONDS;
use crate::types::pan_clock_kind::PanClockKind;

/// What the pan rates remember of the clock between updates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PanClock {
	last_millisecond: Option<i64>,
}

impl PanClock {
	/// The length in seconds of the update that happens at wall-clock time `now_ms`, with `frame_seconds` the exact time the frame took.
	pub fn update_seconds(
		&mut self,
		kind: PanClockKind,
		now_ms: f64,
		frame_seconds: f32,
	) -> f32 {
		let now = now_ms.floor() as i64;
		let previous = self.last_millisecond.replace(now);
		match kind {
			PanClockKind::WholeMilliseconds => {
				previous.map_or(FIRST_UPDATE_SECONDS, |last| (now - last) as f32 / 1000.0)
			}
			PanClockKind::ExactFrameTime => frame_seconds,
		}
	}
}
