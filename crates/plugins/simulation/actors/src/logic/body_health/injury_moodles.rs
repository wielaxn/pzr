//! The Bleeding and Injured moodle levels (spec injury-medicine M2, M3; body-and-moodles BM7).

use crate::logic::body_parts::{BodyPart, Injuries};
use crate::logic::moodles::{MoodleType, Moodles};

/// M3: the Bleeding moodle reaches at most this level.
const BLEEDING_TOP_LEVEL: u8 = 4;
/// BM7: the Food Eaten timer is above these values for levels 1 to 4.
const FOOD_EATEN_THRESHOLDS: [f32; 4] = [0.0, 1600.0, 3200.0, 4800.0];
/// M2: overall health strictly below these values gives levels 1 to 4.
const INJURED_THRESHOLDS: [f32; 4] = [80.0, 60.0, 40.0, 25.0];

/// M3, BM7: the number of parts with the bleeding flag, at most 4, and 4 whenever the Neck bleeds.
pub fn bleeding_level(injuries: &Injuries) -> u8 {
	if injuries.part(BodyPart::Neck).bleeds() {
		return BLEEDING_TOP_LEVEL;
	}
	let flagged = BodyPart::ALL.iter().filter(|&&part| injuries.part(part).bleeding).count() as u8;
	flagged.min(BLEEDING_TOP_LEVEL)
}

/// M2: the number of thresholds overall health is strictly below.
pub fn injured_level(overall_health: f32) -> u8 {
	INJURED_THRESHOLDS.iter().filter(|&&threshold| overall_health < threshold).count() as u8
}

/// BM7: the number of thresholds the Food Eaten timer is strictly above.
pub fn food_eaten_level(timer: f32) -> u8 {
	FOOD_EATEN_THRESHOLDS.iter().filter(|&&threshold| timer > threshold).count() as u8
}

/// Sets the Bleeding, Injured and Food Eaten moodles from the body as it stands at the start of an update.
pub fn refresh_injury_moodles(
	injuries: &Injuries,
	overall_health: f32,
	food_eaten_timer: f32,
	moodles: &mut Moodles,
) {
	moodles.set_level(MoodleType::Bleeding, bleeding_level(injuries));
	moodles.set_level(MoodleType::Injured, injured_level(overall_health));
	moodles.set_level(MoodleType::FoodEaten, food_eaten_level(food_eaten_timer));
}

#[cfg(test)]
mod tests {
	use super::*;

	// spec M2: strictly below 80, 60, 40 and 25.
	#[test]
	fn injured_counts_the_thresholds_above_the_health() {
		assert_eq!(injured_level(80.0), 0);
		assert_eq!(injured_level(79.9), 1);
		assert_eq!(injured_level(40.0), 2);
		assert_eq!(injured_level(24.9), 4);
	}

	// ledger: ui.body.moodle.levels.001
	// spec BM7: the Food Eaten timer's levels are the counts of 0, 1,600, 3,200 and 4,800 it is strictly above.
	#[test]
	fn food_eaten_counts_the_timer_limits_it_is_above() {
		assert_eq!(food_eaten_level(0.0), 0);
		assert_eq!(food_eaten_level(0.5), 1);
		assert_eq!(food_eaten_level(1600.0), 1);
		assert_eq!(food_eaten_level(3300.0), 3);
		assert_eq!(food_eaten_level(11000.0), 4);
	}

	// spec M3, BM7: a count of the flags, 4 at most, 4 for a bleeding neck.
	#[test]
	fn bleeding_counts_parts_and_a_neck_makes_it_four() {
		let mut injuries = Injuries::new();
		injuries.part_mut(BodyPart::HandLeft).bleeding = true;
		injuries.part_mut(BodyPart::HandRight).bleeding = true;
		assert_eq!(bleeding_level(&injuries), 2);
		injuries.part_mut(BodyPart::Neck).bleeding_time = 2.0;
		assert_eq!(bleeding_level(&injuries), 4);
		for part in BodyPart::ALL {
			injuries.part_mut(part).bleeding = true;
		}
		injuries.part_mut(BodyPart::Neck).bleeding_time = 0.0;
		assert_eq!(bleeding_level(&injuries), 4);
	}
}
