//! The blink of the moodle the core names (spec/ui/body-and-moodles.md BM5): one alpha shared by the border and the picture, moving up and down.

/// The alpha moves by this much a frame at the reference interface rate (BM5).
const BLINK_STEP: f32 = 0.1;
/// The interface rate the step is for (BM5).
const REFERENCE_RATE: f32 = 30.0;

/// The blink alpha and the way it moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoodleBlink {
	pub alpha: f32,
	rising: bool,
}

impl Default for MoodleBlink {
	fn default() -> Self {
		MoodleBlink {
			alpha: 1.0,
			rising: false,
		}
	}
}

impl MoodleBlink {
	/// One rendered frame: the alpha moves, and turns at 1 and at 0. With no moodle blinking it rests at 1.
	pub fn step(
		&mut self,
		anything_blinks: bool,
		interface_rate: f32,
	) {
		if !anything_blinks {
			*self = MoodleBlink::default();
			return;
		}
		let step = BLINK_STEP * (REFERENCE_RATE / interface_rate);
		if self.rising {
			self.alpha += step;
			if self.alpha >= 1.0 {
				self.alpha = 1.0;
				self.rising = false;
			}
		} else {
			self.alpha -= step;
			if self.alpha <= 0.0 {
				self.alpha = 0.0;
				self.rising = true;
			}
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// ledger: ui.body.moodle.wiggle.001
	// spec BM5: the alpha falls to 0 and rises to 1 by 0.1 x (30 / rate) a frame; with nothing blinking it is 1.
	#[test]
	fn the_alpha_turns_at_both_ends_and_rests_at_one() {
		let mut blink = MoodleBlink::default();
		let mut frames = 0;
		while blink.alpha > 0.0 && frames < 20 {
			blink.step(true, 30.0);
			frames += 1;
		}
		assert!((10..=11).contains(&frames), "{frames} frames down");
		while blink.alpha < 1.0 && frames < 40 {
			blink.step(true, 30.0);
			frames += 1;
		}
		assert_eq!(blink.alpha, 1.0);
		blink.step(true, 60.0);
		assert!((blink.alpha - 0.95).abs() < 1e-6);
		blink.step(false, 60.0);
		assert_eq!(blink.alpha, 1.0);
	}
}
