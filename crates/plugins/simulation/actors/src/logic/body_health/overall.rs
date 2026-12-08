//! The body's overall health from the parts' health, and the health taken or given to the whole body (spec injury-medicine P2 to P4).

use crate::logic::body_parts::{BODY_PART_COUNT, BodyPart, FULL_PART_HEALTH, Injuries, PartInjury};

/// P2: overall health of a body with no loss.
pub const FULL_OVERALL_HEALTH: f32 = 100.0;
/// P2: a part's share is a number of points out of this.
const PERCENT: f64 = 100.0;

impl Injuries {
	/// P2: `max(0, 100 - sum of S x (100 - health) / 100)` over the parts.
	pub fn overall_health(&self) -> f32 {
		let lost: f64 = BodyPart::ALL
			.iter()
			.map(|&part| {
				let missing = f64::from(
					FULL_PART_HEALTH - self.part(part).health.clamp(0.0, FULL_PART_HEALTH),
				);
				f64::from(part.share()) * missing / PERCENT
			})
			.sum();
		(PERCENT - lost).max(0.0) as f32
	}

	/// P4: takes `points` off the whole body, an equal share of them from each part (so a part with a small share loses more of its own
	/// health), each floored at 0.
	pub fn reduce_general_health(
		&mut self,
		points: f64,
	) {
		let per_part = points / BODY_PART_COUNT as f64;
		for part in BodyPart::ALL {
			let loss = per_part * PERCENT / f64::from(part.share());
			let injury = self.part_mut(part);
			injury.health = (f64::from(injury.health) - loss).max(0.0) as f32;
		}
	}

	// pzr:dev D1701 health given to the whole body goes in equal shares to the parts below 100 (an equal share of the amount in part-health points); the original's unit of the share is source only
	/// DG11: gives `amount` of health back, an equal share to each part whose health is below 100, each capped at 100.
	pub fn add_general_health(
		&mut self,
		amount: f64,
	) {
		let hurt =
			BodyPart::ALL.iter().filter(|&&part| self.part(part).health < FULL_PART_HEALTH).count();
		if hurt == 0 {
			return;
		}
		let share = amount / hurt as f64;
		for part in BodyPart::ALL {
			let injury = self.part_mut(part);
			if injury.health < FULL_PART_HEALTH {
				injury.health =
					(f64::from(injury.health) + share).min(f64::from(FULL_PART_HEALTH)) as f32;
			}
		}
	}

	/// Every part healthy again and every wound gone.
	pub fn restore_full_health(&mut self) {
		for part in BodyPart::ALL {
			*self.part_mut(part) = PartInjury::default();
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec P2: Hand_L at 0 gives 90, Head at 0 gives 40, Neck at 0 gives 30, Torso_Upper at 0 gives 65.
	#[test]
	fn overall_health_is_a_weighted_sum() {
		for (part, expected) in [
			(BodyPart::HandLeft, 90.0),
			(BodyPart::Head, 40.0),
			(BodyPart::Neck, 30.0),
			(BodyPart::TorsoUpper, 65.0),
		] {
			let mut injuries = Injuries::new();
			injuries.part_mut(part).health = 0.0;
			assert!((injuries.overall_health() - expected).abs() < 1e-4, "{part:?}");
		}
	}

	// spec P4: taking x points off the body lowers overall health by exactly x (x from 1 to 150).
	#[test]
	fn a_general_reduction_takes_exactly_its_points_until_the_floor() {
		let mut injuries = Injuries::new();
		injuries.reduce_general_health(12.5);
		assert!((injuries.overall_health() - 87.5).abs() < 1e-3);
		injuries.reduce_general_health(150.0);
		assert_eq!(injuries.overall_health(), 0.0);
	}

	#[test]
	fn adding_health_goes_only_to_the_hurt_parts() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::Head).health = 50.0;
		injuries.add_general_health(0.5);
		assert!((injuries.part(BodyPart::Head).health - 50.5).abs() < 1e-5);
		assert_eq!(injuries.part(BodyPart::HandLeft).health, 100.0);
	}

	#[test]
	fn restoring_clears_wounds_and_health() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::Groin).health = 10.0;
		injuries.part_mut(BodyPart::Groin).cut_time = 4.0;
		injuries.restore_full_health();
		assert_eq!(*injuries.part(BodyPart::Groin), PartInjury::default());
	}
}
