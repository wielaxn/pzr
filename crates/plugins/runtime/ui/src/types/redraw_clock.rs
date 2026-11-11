/// The "thirty-frame" unit the accumulator counts in: one frame at 30 frames a second adds 1 (spec/ui/render-stage.md G12).
const THIRTY_FRAME_UNIT: f64 = 30.0;

/// When the interface picture is drawn again, if it is drawn into a picture of its own: every frame the accumulator grows by `30 / frames per
/// second` and the picture is redrawn once the accumulator reaches `30 / interface frames per second` (the option `uiRenderFPS`); the remainder stays.
/// Frames that do not redraw show the picture of the last redraw (spec/ui/render-stage.md G12, spec/ui/scaling.md S13).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RedrawClock {
	accumulator: f64,
}

impl RedrawClock {
	/// One frame at `frames_per_second`; whether the picture is redrawn in it. An interface rate above the frame rate redraws every frame.
	pub fn advance(
		&mut self,
		frames_per_second: f64,
		interface_frames_per_second: f64,
	) -> bool {
		if frames_per_second <= 0.0 || interface_frames_per_second <= 0.0 {
			return true;
		}
		self.accumulator += THIRTY_FRAME_UNIT / frames_per_second;
		let interval = THIRTY_FRAME_UNIT / interface_frames_per_second;
		if self.accumulator < interval {
			return false;
		}
		self.accumulator -= interval;
		true
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn redraws_in(
		frames: u32,
		frames_per_second: f64,
		interface_frames_per_second: f64,
	) -> u32 {
		let mut clock = RedrawClock::default();
		(0..frames)
			.filter(|_| clock.advance(frames_per_second, interface_frames_per_second))
			.count() as u32
	}

	/// G12 as measured at about 60 frames a second: the panel's render ran 20 times in 120 frames at `uiRenderFPS` 10, 60 at 30, and (119, that is
	/// every frame but for the timing of the first) at 60.
	#[test]
	fn the_interface_is_redrawn_the_option_s_number_of_times_a_second() {
		assert_eq!(redraws_in(120, 60.0, 10.0), 20);
		assert_eq!(redraws_in(120, 60.0, 30.0), 60);
		assert_eq!(redraws_in(120, 60.0, 60.0), 120);
	}

	#[test]
	fn an_interface_rate_above_the_frame_rate_redraws_every_frame() {
		assert_eq!(redraws_in(100, 30.0, 120.0), 100);
		assert_eq!(redraws_in(10, 0.0, 60.0), 10);
	}
}
