//! What the last present of a pass did: how the swapchain answered the request for an image, and how long each step took.

use std::time::Duration;

/// How the swapchain answered a request for the next image. `Suboptimal` and `Outdated` make the display configure the swapchain again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcquireOutcome {
	Success,
	Suboptimal,
	Outdated,
	Lost,
	Timeout,
	Occluded,
	Validation,
}

impl AcquireOutcome {
	/// The word the frame trace writes.
	pub fn name(self) -> &'static str {
		match self {
			AcquireOutcome::Success => "success",
			AcquireOutcome::Suboptimal => "suboptimal",
			AcquireOutcome::Outdated => "outdated",
			AcquireOutcome::Lost => "lost",
			AcquireOutcome::Timeout => "timeout",
			AcquireOutcome::Occluded => "occluded",
			AcquireOutcome::Validation => "validation",
		}
	}
}

/// The steps of one present: asking for the image (where the vertical sync wait is), putting the picture on it, and handing it to the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PresentTimes {
	pub outcome: AcquireOutcome,
	pub acquire: Duration,
	pub blit: Duration,
	pub present: Duration,
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn every_outcome_has_its_own_word() {
		let all = [
			AcquireOutcome::Success,
			AcquireOutcome::Suboptimal,
			AcquireOutcome::Outdated,
			AcquireOutcome::Lost,
			AcquireOutcome::Timeout,
			AcquireOutcome::Occluded,
			AcquireOutcome::Validation,
		];
		let mut words: Vec<&str> = all.iter().map(|outcome| outcome.name()).collect();
		words.sort_unstable();
		words.dedup();
		assert_eq!(words.len(), all.len());
	}
}
