//! The Sick moodle's level (spec body-and-moodles BM7).

use crate::logic::extra_stats::{ExtraStat, ExtraStats};
use crate::logic::moodles::{MoodleType, Moodles};
use crate::logic::stats::{BodyStats, Stat};

/// BM7: the number of these limits the sum of the Sickness statistic and the apparent infection (a fraction of 1) strictly exceeds is the level.
const SICK_THRESHOLDS: [f32; 4] = [0.25, 0.5, 0.75, 0.9];
/// The infection statistics are on a scale of 0 to 100.
const INFECTION_SCALE: f32 = 100.0;

/// BM7: the apparent infection is the largest of the fever, the zombie infection and the food sickness.
pub fn apparent_infection(extra: &ExtraStats) -> f32 {
	[ExtraStat::ZombieFever, ExtraStat::ZombieInfection, ExtraStat::FoodSickness]
		.into_iter()
		.map(|stat| extra.get(stat))
		.fold(0.0, f32::max)
}

/// BM7: the Sick level for a Sickness statistic and an apparent infection on the scale of 0 to 100.
pub fn sick_level(
	sickness: f32,
	apparent_infection: f32,
) -> u8 {
	let sum = apparent_infection / INFECTION_SCALE + sickness;
	SICK_THRESHOLDS.iter().filter(|&&threshold| sum > threshold).count() as u8
}

/// Sets the Sick moodle from the statistics as they stand at the start of an update.
pub fn refresh_sick_moodle(
	stats: &BodyStats,
	extra: &ExtraStats,
	moodles: &mut Moodles,
) {
	moodles.set_level(
		MoodleType::Sick,
		sick_level(stats.get(Stat::Sickness), apparent_infection(extra)),
	);
}

#[cfg(test)]
mod tests {
	use super::*;

	// ledger: ui.body.moodle.levels.001
	// spec BM7: the thresholds 0.25, 0.5, 0.75, 0.9 are strict, on the Sickness statistic plus the apparent infection over 100.
	#[test]
	fn sick_counts_the_limits_the_sum_is_strictly_above() {
		assert_eq!(sick_level(0.25, 0.0), 0);
		assert_eq!(sick_level(0.26, 0.0), 1);
		assert_eq!(sick_level(0.0, 50.0), 1);
		assert_eq!(sick_level(0.0, 60.0), 2);
		assert_eq!(sick_level(0.0, 76.0), 3);
		assert_eq!(sick_level(0.5, 41.0), 4);
	}

	// spec BM7 and the stock's reading with the food-sickness statistic at 60 (probe d6b: Sick level 2).
	#[test]
	fn the_apparent_infection_is_the_largest_of_the_three() {
		let mut extra = ExtraStats::default();
		extra.set(ExtraStat::FoodSickness, 60.0);
		extra.set(ExtraStat::ZombieFever, 10.0);
		assert_eq!(apparent_infection(&extra), 60.0);
		let mut moodles = Moodles::new();
		refresh_sick_moodle(&BodyStats::default(), &extra, &mut moodles);
		assert_eq!(moodles.level(MoodleType::Sick), 2);
	}
}
