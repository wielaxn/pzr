//! The health a wounded part loses in one update (spec injury-medicine D1, D4, D5, D11).

use crate::logic::body_health::wound_kinds::WoundKind;
use crate::logic::body_parts::{BodyPart, PartInjury};

/// D1: the Neck loses this many times the steady amount.
const NECK_LOSS_FACTOR: f64 = 5.0;
/// D1: and this much more per update and unit of the multiplier, bleeding or not. fitted
const NECK_EXTRA_LOSS: f64 = 0.008;
/// D4: a bandaged deep wound still loses this much per update and unit of the multiplier. fitted: one reading, torso, bleeding time 4.
const BANDAGED_DEEP_WOUND_LOSS: f64 = 0.006948;

/// D1, D11: the steady loss of the part for one update: the sum of its wounds' amounts, five times that and a constant for the Neck.
pub fn steady_loss(
	part: BodyPart,
	injury: &PartInjury,
	multiplier: f64,
) -> f64 {
	if injury.bandaged {
		return if injury.carries(WoundKind::DeepWound) {
			BANDAGED_DEEP_WOUND_LOSS * multiplier
		} else {
			0.0
		};
	}
	let sum: f64 = injury.carried_wounds().map(WoundKind::steady_loss).sum();
	if part == BodyPart::Neck {
		return (sum * NECK_LOSS_FACTOR + NECK_EXTRA_LOSS) * multiplier;
	}
	sum * multiplier
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec D1: a bite on the upper arm loses 0.0104997 per update and unit of multiplier; the Neck five times that and 0.008.
	#[test]
	fn the_neck_loses_five_times_and_a_constant() {
		let bite = PartInjury {
			bite_time: 60.0,
			..PartInjury::default()
		};
		assert!((steady_loss(BodyPart::UpperArmLeft, &bite, 1.0) - 0.0104997).abs() < 1e-9);
		assert!((steady_loss(BodyPart::Neck, &bite, 1.0) - (0.0104997 * 5.0 + 0.008)).abs() < 1e-9);
	}

	// spec D4: a bandage stops the loss of a bite; a bandaged deep wound loses 0.0069 per update.
	#[test]
	fn a_bandage_stops_all_but_a_deep_wound() {
		let mut bite = PartInjury {
			bite_time: 60.0,
			bandaged: true,
			..PartInjury::default()
		};
		assert_eq!(steady_loss(BodyPart::HandLeft, &bite, 4.5), 0.0);
		bite.deep_wound_time = 5.0;
		assert!((steady_loss(BodyPart::HandLeft, &bite, 4.5) - 0.006948 * 4.5).abs() < 1e-9);
	}
}
