//! The weight ramp of a node (animation-state AS13).

use pz_skeleton::ease;

/// Whether a node is fading in or out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FadeDirection {
	In,
	Out,
}

/// The ramp of a node's weight. The node has a progress from 0 to 1 and its weight is the ease curve of the progress. Fading in moves the
/// progress up, fading out moves it down, each over its own time, so a node that leaves before it has risen fully goes back down the
/// way it came (the stock's idle node, which had risen for two updates of 18, falls to a quarter of that in one update of a 12-update
/// blend-out: trace `anim_turns`), and a node chosen again goes up from where it is. A blend time of 0 jumps at once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeFade {
	pub direction: FadeDirection,
	/// The progress at the start of this ramp.
	pub start: f32,
	pub duration: f32,
	pub elapsed: f32,
}

impl NodeFade {
	/// A node that enters: from weight 0 up to 1.
	pub fn rising(duration: f32) -> NodeFade {
		NodeFade::rising_from(0.0, duration)
	}

	/// A node that goes up from the given progress.
	pub fn rising_from(
		progress: f32,
		duration: f32,
	) -> NodeFade {
		NodeFade {
			direction: FadeDirection::In,
			start: progress,
			duration,
			elapsed: 0.0,
		}
	}

	/// A node that leaves: down from the given progress to 0.
	pub fn falling(
		progress: f32,
		duration: f32,
	) -> NodeFade {
		NodeFade {
			direction: FadeDirection::Out,
			start: progress,
			duration,
			elapsed: 0.0,
		}
	}

	/// How far up the ramp the node is now, 0 to 1.
	pub fn progress(&self) -> f32 {
		if self.duration <= 0.0 {
			return match self.direction {
				FadeDirection::In => 1.0,
				FadeDirection::Out => 0.0,
			};
		}
		let moved = self.elapsed / self.duration;
		match self.direction {
			FadeDirection::In => (self.start + moved).min(1.0),
			FadeDirection::Out => (self.start - moved).max(0.0),
		}
	}

	/// The weight now: the ease curve of the progress.
	pub fn weight(&self) -> f32 {
		ease(self.progress())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_node_that_leaves_half_risen_goes_back_down_the_way_it_came() {
		let mut rise = NodeFade::rising(0.3);
		rise.elapsed = 2.0 / 60.0;
		let risen = rise.progress();
		let mut fall = NodeFade::falling(risen, 0.2);
		fall.elapsed = 1.0 / 60.0;
		// ease of (2/18 - 1/12) = 2 (1/36)^2
		assert!((fall.weight() - 2.0 * (1.0 / 36.0f32).powi(2)).abs() < 1e-6, "{}", fall.weight());
	}

	#[test]
	fn a_full_node_falls_by_the_mirrored_curve_and_a_zero_time_jumps() {
		let mut fall = NodeFade::falling(1.0, 0.3);
		fall.elapsed = 4.0 / 60.0;
		assert!((fall.weight() - (1.0 - 2.0 * (4.0f32 / 18.0).powi(2))).abs() < 1e-6);
		assert_eq!(NodeFade::falling(1.0, 0.0).weight(), 0.0);
		assert_eq!(NodeFade::rising(0.0).weight(), 1.0);
	}
}
