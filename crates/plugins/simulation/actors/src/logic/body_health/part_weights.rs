//! What each of the 17 body parts weighs (spec injury-medicine P1): its share of the whole body, how long its wounds bleed
//! and how much it hurts.

use crate::logic::body_parts::BodyPart;

/// One row of the table of P1.
struct PartWeights {
	/// How many points of overall health are lost when the part is at 0.
	share: f32,
	/// The factor a wound's bleeding time is multiplied by (W3).
	bleeding_factor: f32,
	/// The weight of the part's pain in the Pain statistic (D8).
	pain_weight: f32,
}

const fn row(
	share: f32,
	bleeding_factor: f32,
	pain_weight: f32,
) -> PartWeights {
	PartWeights {
		share,
		bleeding_factor,
		pain_weight,
	}
}

/// P1, in the order of [`BodyPart::ALL`].
const WEIGHTS: [PartWeights; 17] = [
	row(10.0, 1.0, 1.0),
	row(10.0, 1.0, 1.0),
	row(20.0, 1.5, 1.2),
	row(20.0, 1.5, 1.2),
	row(30.0, 2.0, 1.2),
	row(30.0, 2.0, 1.2),
	row(35.0, 2.5, 1.4),
	row(40.0, 4.5, 1.56),
	row(60.0, 5.0, 1.6),
	row(70.0, 7.5, 1.6),
	row(40.0, 2.5, 1.4),
	row(30.0, 2.0, 1.4),
	row(30.0, 2.0, 1.4),
	row(20.0, 1.5, 1.2),
	row(20.0, 1.5, 1.2),
	row(20.0, 1.0, 1.0),
	row(20.0, 1.0, 1.0),
];

impl BodyPart {
	/// P1: the points of overall health the part holds.
	pub fn share(self) -> f32 {
		WEIGHTS[self.index()].share
	}

	/// P1, W3: the factor of a wound's bleeding time on this part.
	pub fn bleeding_factor(self) -> f32 {
		WEIGHTS[self.index()].bleeding_factor
	}

	/// P1, D8: the weight of the part's pain.
	pub fn pain_weight(self) -> f32 {
		WEIGHTS[self.index()].pain_weight
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec P2: the shares add up to 17 parts' worth of a whole body of 100 only through the weighted sum; the table values are exact.
	#[test]
	fn the_table_has_the_measured_shares() {
		assert_eq!(BodyPart::HandLeft.share(), 10.0);
		assert_eq!(BodyPart::Head.share(), 60.0);
		assert_eq!(BodyPart::Neck.share(), 70.0);
		assert_eq!(BodyPart::Neck.bleeding_factor(), 7.5);
		assert_eq!(BodyPart::TorsoLower.pain_weight(), 1.56);
	}
}
