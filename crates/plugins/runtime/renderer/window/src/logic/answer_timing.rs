//! Where the time of one answer of the scene thread went, on the wall clock from the main thread's ask to the answer's sending.
//!
//! The parts are measured with their own clocks (the wait in the mailbox, the preparing, one lap per stage of the request, the finishing),
//! so what they leave out of the whole is real time that no part covers. spec/render/window-pacing.md (the thread answers in about 21 ms
//! and the step laps inside the stages add up to 6.4 ms of it).

use std::time::Duration;

/// The stages of a request, in the order they run (`SceneStage::ALL`).
pub const STAGE_NAMES: [&str; 5] = ["check", "redraw", "larger", "window", "answer"];

/// The time of one answer, split into the parts that follow each other.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AnswerTiming {
	/// From the ask on the main thread to the thread taking the request (the thread was busy with an earlier one).
	pub mailbox_wait: Duration,
	/// From taking the request to the first stage: the played body, the tree clock and the request put in place.
	pub preparing: Duration,
	/// One lap per stage of the request, in [`STAGE_NAMES`] order.
	pub stages: [Duration; 5],
	/// From the last stage to the answer's sending: the check against the exact picture of a test run and the messages.
	pub finishing: Duration,
	/// From the ask to the answer's sending, on one clock.
	pub total: Duration,
}

impl AnswerTiming {
	/// Every part added up.
	pub fn parts_sum(&self) -> Duration {
		self.mailbox_wait + self.preparing + self.stages.iter().sum::<Duration>() + self.finishing
	}

	/// The time no part covers (the end of the tick), as a share of the whole answer; 0 when the answer took no time.
	pub fn unaccounted_share(&self) -> f64 {
		let total = self.total.as_secs_f64();
		if total <= 0.0 {
			return 0.0;
		}
		(total - self.parts_sum().as_secs_f64()).abs() / total
	}

	/// Every part with its name, in the order the answer went through them.
	pub fn named_parts(&self) -> Vec<(&'static str, Duration)> {
		let mut parts = vec![("mailbox wait", self.mailbox_wait), ("preparing", self.preparing)];
		parts.extend(STAGE_NAMES.iter().copied().zip(self.stages));
		parts.push(("finishing", self.finishing));
		parts
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn millis(value: u64) -> Duration {
		Duration::from_millis(value)
	}

	fn answer() -> AnswerTiming {
		AnswerTiming {
			mailbox_wait: millis(6),
			preparing: millis(1),
			stages: [millis(9), millis(2), millis(0), millis(0), millis(1)],
			finishing: millis(1),
			total: millis(20),
		}
	}

	/// The parts that follow each other add up to the answer; what is left is the share no part measured.
	#[test]
	fn the_parts_add_up_to_the_answer() {
		let answer = answer();
		assert_eq!(answer.parts_sum(), millis(20));
		assert!(answer.unaccounted_share() < 0.05);
	}

	#[test]
	fn a_missing_part_shows_as_unaccounted_time() {
		let mut answer = answer();
		answer.total = millis(25);
		assert!((answer.unaccounted_share() - 0.2).abs() < 1e-9);
	}

	#[test]
	fn every_stage_of_a_request_has_a_name() {
		assert_eq!(STAGE_NAMES.len(), crate::ecs::scene::stages::SceneStage::ALL.len());
	}

	#[test]
	fn the_named_parts_follow_the_order_of_the_request() {
		let names: Vec<&str> = answer().named_parts().iter().map(|part| part.0).collect();
		assert_eq!(
			names,
			[
				"mailbox wait",
				"preparing",
				"check",
				"redraw",
				"larger",
				"window",
				"answer",
				"finishing"
			]
		);
	}
}
