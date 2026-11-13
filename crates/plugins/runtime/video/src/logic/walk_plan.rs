//! How a video gets from the frame it is at to the frame the clock asks for. Only the first frame of a file is a key frame, so a seek costs as many
//! decodes as the way to the frame; the cheaper way is taken (measured: seeking to frame 900 took 950 ms, a decode took 1 ms, spec/ui/video.md BB15).

/// The way to a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Walk {
	/// Decode each frame on from the current one (wrapping at the end) up to the target.
	Forward {
		/// How many frames are decoded after the current one, the target included.
		steps: u32,
	},
	/// Seek to frame 1, then decode each frame up to the target.
	FromStart {
		/// How many frames are decoded after frame 1, the target included.
		steps: u32,
	},
}

/// The cheaper way from `current` to `target` (both counted from 1, in a video of `frame_count` frames): forward when the target is ahead or
/// the way round the end is shorter than the way from the start.
pub fn plan_walk(
	frame_count: u32,
	current: u32,
	target: u32,
) -> Walk {
	if target >= current {
		return Walk::Forward {
			steps: target - current,
		};
	}
	// Decodes needed: the way round the end decodes each frame after the current one; the way from the start decodes frames 1 to the target.
	let round_the_end = frame_count - current + target;
	if round_the_end <= target {
		Walk::Forward {
			steps: round_the_end,
		}
	} else {
		Walk::FromStart {
			steps: target - 1,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_frame_ahead_is_walked_forward() {
		assert_eq!(
			plan_walk(1800, 10, 14),
			Walk::Forward {
				steps: 4
			}
		);
		assert_eq!(
			plan_walk(1800, 10, 10),
			Walk::Forward {
				steps: 0
			}
		);
	}

	#[test]
	fn the_wrap_at_the_end_is_one_step() {
		assert_eq!(
			plan_walk(1800, 1800, 1),
			Walk::Forward {
				steps: 1
			}
		);
		assert_eq!(
			plan_walk(1800, 1799, 3),
			Walk::FromStart {
				steps: 2
			}
		);
	}

	#[test]
	fn a_frame_behind_is_taken_from_the_start_when_that_is_shorter() {
		assert_eq!(
			plan_walk(1800, 900, 20),
			Walk::FromStart {
				steps: 19
			}
		);
	}
}
