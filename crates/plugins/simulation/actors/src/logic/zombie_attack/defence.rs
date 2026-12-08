//! What the worn clothes defend at a part against a zombie's wound (spec clothing H2).

use crate::logic::body_parts::{BODY_PART_COUNT, BodyPart};
use crate::logic::combat::zombie_wound::ZombieWoundKind;

/// The most a part's defence can be, in percent.
const MOST_DEFENCE: f32 = 100.0;
const PERCENT: f64 = 100.0;

/// The defence worn at one part, per kind of wound, in percent (clothing: bite defence for a bite, scratch defence for the other two).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Defense {
	pub bite: f32,
	pub scratch: f32,
}

impl Defense {
	/// The defence that works against a wound of this kind.
	pub fn against(
		self,
		kind: ZombieWoundKind,
	) -> f32 {
		match kind {
			ZombieWoundKind::Bite => self.bite,
			ZombieWoundKind::Laceration | ZombieWoundKind::Scratch => self.scratch,
		}
	}
}

/// The defence at every part of the body, in the body's order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyDefense(pub [Defense; BODY_PART_COUNT]);

impl BodyDefense {
	pub fn naked() -> BodyDefense {
		BodyDefense([Defense::default(); BODY_PART_COUNT])
	}

	/// The same defence on every part (a test of one garment's cell).
	pub fn everywhere(defense: Defense) -> BodyDefense {
		BodyDefense([defense; BODY_PART_COUNT])
	}

	pub fn at(
		&self,
		part: BodyPart,
	) -> Defense {
		self.0[part.index()]
	}
}

/// H2: whether the wound gets through the worn defence for its kind (a percentage, at most 100), from a draw in `[0, 1)`. The wound is stopped
/// with a chance equal to the defence.
pub fn wound_gets_through(
	defense_percent: f32,
	draw: f64,
) -> bool {
	draw * PERCENT >= f64::from(defense_percent.min(MOST_DEFENCE))
}
