//! One door or gate in the middle of its swing: the clip it plays, how far along it is and when it is over (spec `spec/render/object-animations.md`
//! OA2, OA3).

use crate::view::SquarePos;

/// The clip plays at one and a half times its own speed (OA3, from the install's scripts).
pub const CLIP_SPEED: f32 = 1.5;
/// Seconds of the clip's own clock one raw update multiplier stands for.
///
/// fitted: the animating flag of a standard door (clip 0.4583 s) stays set for 11 updates and of a gate (0.5 s) for 12 (spec OA-M1, M2: 8 doors,
/// open and close), which any step of 0.0385 to 0.0417 clip seconds an update gives when the flag falls in the update the clip's time reaches its
/// length. This step is 0.04: the raw multiplier of an update at 60 a second (0.8) over 30, times the clip speed. The multiplier brings the speed control's
/// factor with it. The two counts do not tell this clock from one of 1/36 second an update that clears the flag an update late.
// pzr:dev D1320 the swing's clock is a fitted step of 0.04 clip seconds an update that ends the flag on reaching the clip's length; the stock's own clock is not known
pub const SECONDS_PER_RAW_MULTIPLIER: f32 = 1.0 / 30.0;

/// The clip a toggle plays: `Open` when the door is now open, `Close` when it is now closed (OA2).
pub const OPEN_CLIP: &str = "Open";
pub const CLOSE_CLIP: &str = "Close";

/// A door at a place of the map, swinging.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObjectSwing {
	pub pos: SquarePos,
	/// The object's place in its square's list.
	pub index: usize,
	/// The door is now open: the clip is `Open`; shut: `Close`.
	pub opening: bool,
	/// The clip's length in seconds.
	pub length: f32,
	/// How far the clip has played, in seconds of its own clock.
	pub seconds: f32,
}

impl ObjectSwing {
	/// A swing that has not moved yet.
	pub fn new(
		pos: SquarePos,
		index: usize,
		opening: bool,
		length: f32,
	) -> ObjectSwing {
		ObjectSwing {
			pos,
			index,
			opening,
			length,
			seconds: 0.0,
		}
	}

	/// The name of the clip being played.
	pub fn clip_name(&self) -> &'static str {
		if self.opening {
			OPEN_CLIP
		} else {
			CLOSE_CLIP
		}
	}

	/// Moves the clip on by one update of a game whose update multiplier is `raw_multiplier` (the clip stops at its end).
	pub fn advance(
		&mut self,
		raw_multiplier: f32,
	) {
		let step = raw_multiplier * SECONDS_PER_RAW_MULTIPLIER * CLIP_SPEED;
		self.seconds = (self.seconds + step).min(self.length);
	}

	/// The clip has reached its end.
	pub fn is_over(&self) -> bool {
		self.seconds >= self.length
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// The raw multiplier of an update of a game that steps 60 times a second.
	const RAW_AT_60: f32 = 0.8;

	fn updates_until_over(length: f32) -> usize {
		let mut swing = ObjectSwing::new(SquarePos::new(0, 0, 0), 0, true, length);
		let mut updates = 0;
		while !swing.is_over() {
			swing.advance(RAW_AT_60);
			updates += 1;
		}
		updates
	}

	// spec: OA-M1, OA-M2: set in rows 1 to 11 for 0.4583 s, 1 to 12 for 0.5 s: over in the 12th and the 13th update.
	#[test]
	fn a_standard_door_is_over_in_the_twelfth_update_and_a_gate_in_the_thirteenth() {
		assert_eq!(updates_until_over(2200.0 / 4800.0), 12);
		assert_eq!(updates_until_over(0.5), 13);
	}

	#[test]
	fn the_clip_is_named_by_the_state_the_door_is_in_now() {
		let mut swing = ObjectSwing::new(SquarePos::new(0, 0, 0), 0, true, 0.5);
		assert_eq!(swing.clip_name(), "Open");
		swing.opening = false;
		assert_eq!(swing.clip_name(), "Close");
	}
}
