//! What bleeding takes from the whole body (spec injury-medicine D6, D11; player-danger DG11a).

use crate::logic::body_parts::{BodyPart, Injuries};

/// DG11a: each bleeding part's own loss, in points of overall health, is this times its damage scaler, the multiplier and its
/// bleeding time over `BLEEDING_TIME_DIVISOR`.
const BLEEDING_LOSS_FACTOR: f64 = 0.2857;
const BLEEDING_TIME_DIVISOR: f64 = 10.0;
/// P1: every part's damage scaler is 1/175; the Neck's is five times as large.
const DAMAGE_SCALER: f64 = 1.0 / 175.0;
const NECK_SCALER_FACTOR: f64 = 5.0;
/// DG11 (7): the Bleeding moodle at its top level costs this much overall health per update and unit of the multiplier.
const BLEEDING_MOODLE_LOSS: f64 = 0.0165;

/// DG11a: the points of overall health the bleeding of one part takes in one update.
fn bleeding_points(
	part: BodyPart,
	bleeding_time: f32,
	multiplier: f64,
) -> f64 {
	let scaler = if part == BodyPart::Neck {
		DAMAGE_SCALER * NECK_SCALER_FACTOR
	} else {
		DAMAGE_SCALER
	};
	BLEEDING_LOSS_FACTOR * scaler * multiplier * f64::from(bleeding_time) / BLEEDING_TIME_DIVISOR
}

impl Injuries {
	/// DG11a: the points of overall health every bleeding part takes in one update, together.
	pub fn bleeding_points(
		&self,
		multiplier: f64,
	) -> f64 {
		BodyPart::ALL
			.iter()
			.filter(|&&part| self.part(part).bleeds())
			.map(|&part| bleeding_points(part, self.part(part).bleeding_time, multiplier))
			.sum()
	}
}

/// DG11 (7): the points the Bleeding moodle at its top level takes in one update.
pub fn bleeding_moodle_points(multiplier: f64) -> f64 {
	BLEEDING_MOODLE_LOSS * multiplier
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec D6: a bleeding torso with a bleeding time of 4 at multiplier 4.5.
	#[test]
	fn a_bleeding_part_takes_points_by_its_bleeding_time() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::TorsoUpper).bleeding_time = 4.0;
		let points = injuries.bleeding_points(4.5);
		assert!((points - 0.2857 / 175.0 * 4.5 * 4.0 / 10.0).abs() < 1e-12);
	}

	#[test]
	fn a_bandaged_part_does_not_bleed() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::HandLeft).bleeding_time = 4.0;
		injuries.part_mut(BodyPart::HandLeft).bandaged = true;
		assert_eq!(injuries.bleeding_points(1.0), 0.0);
	}
}
