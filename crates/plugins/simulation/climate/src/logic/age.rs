//! The world age: hours since 07:00 of night 0, and the clock reading it stands for (spec calendar-climate O9).

const HOURS_PER_DAY: f64 = 24.0;
/// The hour of day at which a new night count starts (O9: the world age is counted from 07:00).
const DAY_STARTS_AT_HOUR: f64 = 7.0;
/// Hours from midnight to the start of the next counted day, for hours before 07:00.
const HOURS_BEFORE_DAY_START: f64 = 17.0;

/// O9: the world age in hours at `nights` survived and `hour` of the day, in double precision: `24 * nights + hour - 7`, or
/// `24 * nights + hour + 17` before 07:00. The clock keeps this number; items read it as a 32-bit float.
pub fn world_age_in_hours(
	nights: i32,
	hour: f64,
) -> f64 {
	let into_day = if hour >= DAY_STARTS_AT_HOUR {
		hour - DAY_STARTS_AT_HOUR
	} else {
		hour + HOURS_BEFORE_DAY_START
	};
	HOURS_PER_DAY * f64::from(nights) + into_day
}

/// O9 backwards: the nights survived and the hour of day (0 up to 24) at a world age in hours. The night count goes up at 07:00.
pub fn clock_reading_at_age(age_hours: f64) -> (i32, f64) {
	let nights = (age_hours / HOURS_PER_DAY).floor();
	let into_day = age_hours - nights * HOURS_PER_DAY;
	let hour = if into_day < HOURS_BEFORE_DAY_START {
		into_day + DAY_STARTS_AT_HOUR
	} else {
		into_day - HOURS_BEFORE_DAY_START
	};
	(nights as i32, hour)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_world_clock_counts_from_seven_in_the_morning() {
		// spec O9: nights 3, hour 13.5 gives 78.5; before 07:00 the hour counts as hour + 17
		assert_eq!(world_age_in_hours(3, 13.5), 78.5);
		assert_eq!(world_age_in_hours(3, 5.0), 94.0);
	}

	#[test]
	fn the_clock_reading_goes_back_from_the_world_age() {
		// spec O9 read backwards: the night count goes up at 07:00
		for (nights, hour) in [(3, 13.5), (3, 5.0), (0, 7.0), (5, 6.5)] {
			let age = world_age_in_hours(nights, hour);
			assert_eq!(clock_reading_at_age(age), (nights, hour));
		}
	}
}
