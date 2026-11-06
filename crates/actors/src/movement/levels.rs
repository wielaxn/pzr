//! The two moodle levels the speed rules read (spec movement-combat V1).

use super::constants::{ENDURANCE_LEVEL_LIMITS, HEAVY_LOAD_LEVEL_SHARES};

/// V1: the endurance level (0 to 4) of the endurance statistic: one level for each limit it is at or below.
pub fn endurance_level(endurance: f32) -> u8 {
	ENDURANCE_LEVEL_LIMITS
		.iter()
		.filter(|&&limit| endurance <= limit)
		.count() as u8
}

/// V1: the heavy-load level (0 to 4) of the carried weight against the carrying limit: 0 up to the limit, 1 above it,
/// then one more for each share of the limit reached.
pub fn heavy_load_level(carried_weight: f32, carrying_limit: f32) -> u8 {
	let share = carried_weight / carrying_limit;
	if share <= 1.0 {
		return 0;
	}
	1 + HEAVY_LOAD_LEVEL_SHARES
		.iter()
		.filter(|&&from| share >= from)
		.count() as u8
}

#[cfg(test)]
mod tests {
	use super::*;

	// Spec V1 and the oracle: endurance 0.75 reads level 1 (at or below), 0.76 level 0; 0.1 reads 4.
	#[test]
	fn the_endurance_level_counts_the_limits_the_statistic_is_at_or_below() {
		let levels: Vec<u8> = [1.0, 0.76, 0.75, 0.5, 0.25, 0.11, 0.1, 0.0]
			.map(endurance_level)
			.to_vec();
		assert_eq!(levels, [0, 0, 1, 2, 3, 3, 4, 4]);
	}

	// Spec V1 with the carrying limit 6: 6 and 6.1 read 0 and 1, 7.4 and 7.5 read 1 and 2, 8.9 and 9 read 2 and 3.
	#[test]
	fn the_heavy_load_level_steps_at_the_limit_and_each_quarter_above_it() {
		let levels: Vec<u8> = [6.0, 6.1, 7.4, 7.5, 8.9, 9.0, 10.4, 10.5]
			.map(|weight| heavy_load_level(weight, 6.0))
			.to_vec();
		assert_eq!(levels, [0, 1, 1, 2, 2, 3, 3, 4]);
	}
}
