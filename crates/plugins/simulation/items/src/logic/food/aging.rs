//! F3 and F4: food ages with the world clock, slower in a fridge or freezer without power.

use super::Food;

/// F3: `FoodRotSpeed` options 1 to 5 give days of age per day.
const ROT_SPEEDS: [f32; 5] = [1.7, 1.4, 1.0, 0.7, 0.4];
/// F3: the default option.
pub const DEFAULT_ROT_SPEED_OPTION: i32 = 3;
/// F4: `FridgeFactor` options 1 to 6 give the share of time that counts inside a fridge without power.
const FRIDGE_FACTORS: [f32; 6] = [0.4, 0.3, 0.2, 0.1, 0.03, 0.0];
/// F4: the default option.
pub const DEFAULT_FRIDGE_FACTOR_OPTION: i32 = 3;
/// F4: the sandbox `ElecShutModifier` default, in days (sandbox option table).
pub const DEFAULT_ELECTRICITY_SHUT_DAYS: i32 = 14;
const HOURS_PER_DAY: f64 = 24.0;
/// F4: `ElecShutModifier` of -1 means the power never shuts off, so fridges are never unpowered by the option.
const POWER_NEVER_SHUTS: i32 = -1;

/// CO12: the remembered "last aged" time of a food that was never aged.
pub const LAST_AGED_UNSET: f32 = -1.0;

/// The world age in hours, as a 32-bit float (O9: `24 * nights + hour - 7`, or `+ hour + 17` before 07:00).
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct WorldAgeHours(pub f32);

impl WorldAgeHours {
	/// The world age at `nights` survived and `hour` of the day (0 to 24).
	pub fn from_clock(
		nights: i32,
		hour: f64,
	) -> WorldAgeHours {
		WorldAgeHours(world_age_in_hours(nights, hour) as f32)
	}
}

/// The hour of day at which a new night count starts (O9: the world age is counted from 07:00).
const DAY_STARTS_AT_HOUR: f64 = 7.0;
/// Hours from midnight to the start of the next counted day, for hours before 07:00.
const HOURS_BEFORE_DAY_START: f64 = 17.0;

/// O9: the world age in hours at `nights` survived and `hour` of the day, in double precision: `24 * nights + hour - 7`,
/// or `24 * nights + hour + 17` before 07:00. The clock keeps this number; items read it as a 32-bit float.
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

/// O9 backwards: the nights survived and the hour of day (0 up to 24) at a world age in hours. The night count
/// goes up at 07:00.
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

/// F3: days of age per day for a `FoodRotSpeed` option; out-of-range options use the default.
pub fn rot_speed_for_option(option: i32) -> f32 {
	table_value(&ROT_SPEEDS, option, DEFAULT_ROT_SPEED_OPTION)
}

/// F4: the share of time that counts in an unpowered fridge, for a `FridgeFactor` option.
pub fn fridge_factor_for_option(option: i32) -> f32 {
	table_value(&FRIDGE_FACTORS, option, DEFAULT_FRIDGE_FACTOR_OPTION)
}

fn table_value(
	table: &[f32],
	option: i32,
	default_option: i32,
) -> f32 {
	let index = usize::try_from(option - 1).ok().filter(|&i| i < table.len());
	table[index.unwrap_or((default_option - 1) as usize)]
}

/// The sandbox options aging reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgingSettings {
	/// Days of age per day (`FoodRotSpeed`).
	pub rot_speed: f32,
	/// Share of time that counts in a fridge without power (`FridgeFactor`).
	pub fridge_factor: f32,
	/// `ElecShutModifier`: the day the power shuts off, or -1.
	pub electricity_shut_days: i32,
}

impl Default for AgingSettings {
	fn default() -> Self {
		AgingSettings {
			rot_speed: rot_speed_for_option(DEFAULT_ROT_SPEED_OPTION),
			fridge_factor: fridge_factor_for_option(DEFAULT_FRIDGE_FACTOR_OPTION),
			electricity_shut_days: DEFAULT_ELECTRICITY_SHUT_DAYS,
		}
	}
}

impl Food {
	/// `updateAge`, F3 and F4. `in_unpowered_fridge` is true when the outermost container is a fridge or freezer
	/// with no power network behind it.
	pub fn update_age(
		&mut self,
		now: WorldAgeHours,
		in_unpowered_fridge: bool,
		settings: &AgingSettings,
	) {
		let elapsed = now.0;
		let last = if self.last_aged < 0.0 {
			elapsed
		} else {
			self.last_aged.min(elapsed)
		};
		if elapsed > last {
			let hours = if in_unpowered_fridge {
				fridge_adjusted_hours(last, elapsed, settings)
			} else {
				f64::from(elapsed - last)
			};
			let days = hours * f64::from(settings.rot_speed) / HOURS_PER_DAY;
			self.age = (f64::from(self.age) + days) as f32;
		}
		self.last_aged = elapsed;
	}
}

/// F4: the hours that count between `last` and `elapsed` (world age) inside an unpowered fridge. Before the power
/// shuts (day `m`, hour `24 m`) the fridge factor applies; after it, time counts in full.
fn fridge_adjusted_hours(
	last: f32,
	elapsed: f32,
	settings: &AgingSettings,
) -> f64 {
	let shut_days = settings.electricity_shut_days;
	let shut_hour = f64::from(shut_days) * HOURS_PER_DAY;
	let unchanged = f64::from(elapsed - last);
	if shut_days <= POWER_NEVER_SHUTS || f64::from(last) >= shut_hour {
		return unchanged;
	}
	let powered_until = shut_hour.min(f64::from(elapsed)) as f32;
	let mut hours = f64::from((powered_until - last) * settings.fridge_factor);
	if f64::from(elapsed) > shut_hour {
		hours += f64::from(elapsed - shut_hour as f32);
	}
	hours
}

#[cfg(test)]
mod tests {
	use super::super::{Food, FoodScript};
	use super::*;

	/// An apple whose last aging was at this world age.
	fn apple_aged_at(hours: f32) -> Food {
		let mut food = Food::new(FoodScript::sample_apple());
		food.update_age(WorldAgeHours(hours), false, &AgingSettings::default());
		food
	}

	#[test]
	fn the_first_aging_only_sets_the_time() {
		// spec CO12: a food left loose for a day reads age 0 after its first aging
		let mut food = Food::new(FoodScript::sample_apple());
		food.update_age(WorldAgeHours(240.0), false, &AgingSettings::default());
		assert_eq!(food.age(), 0.0);
		food.update_age(WorldAgeHours(264.0), false, &AgingSettings::default());
		assert_eq!(food.age(), 1.0);
	}

	#[test]
	fn the_world_clock_counts_from_seven_in_the_morning() {
		// spec O9: nights 3, hour 13.5 gives 78.5; before 07:00 the hour counts as hour + 17
		assert_eq!(WorldAgeHours::from_clock(3, 13.5).0, 78.5);
		assert_eq!(WorldAgeHours::from_clock(3, 5.0).0, 94.0);
	}

	#[test]
	fn the_clock_reading_goes_back_from_the_world_age() {
		// spec O9 read backwards: the night count goes up at 07:00
		for (nights, hour) in [(3, 13.5), (3, 5.0), (0, 7.0), (5, 6.5)] {
			let age = world_age_in_hours(nights, hour);
			assert_eq!(clock_reading_at_age(age), (nights, hour));
		}
	}

	#[test]
	fn a_day_at_the_default_speed_adds_a_day_of_age() {
		let mut food = apple_aged_at(100.0);
		food.update_age(WorldAgeHours(124.0), false, &AgingSettings::default());
		assert_eq!(food.age(), 1.0);
	}

	#[test]
	fn the_clock_going_back_adds_nothing_and_resets_the_mark() {
		let mut food = apple_aged_at(100.0);
		food.update_age(WorldAgeHours(90.0), false, &AgingSettings::default());
		assert_eq!(food.age(), 0.0);
		food.update_age(WorldAgeHours(114.0), false, &AgingSettings::default());
		assert_eq!(food.age(), 1.0);
	}

	#[test]
	fn an_unpowered_fridge_counts_a_fifth_of_the_time_until_the_power_shuts_off() {
		// FridgeFactor option 3 is 0.2; shut-off at day 14 is hour 336
		let mut food = apple_aged_at(0.0);
		let settings = AgingSettings::default();
		food.update_age(WorldAgeHours(240.0), true, &settings);
		assert_eq!(food.age(), 2.0);
		food.update_age(WorldAgeHours(360.0), true, &settings);
		// 96 hours at a fifth up to hour 336, then 24 full hours
		assert!((food.age() - (2.0 + (96.0 * 0.2 + 24.0) / 24.0)).abs() < 1e-5);
	}

	#[test]
	fn option_tables_run_from_the_slowest_to_fastest_setting() {
		assert_eq!(rot_speed_for_option(1), 1.7);
		assert_eq!(rot_speed_for_option(5), 0.4);
		assert_eq!(fridge_factor_for_option(1), 0.4);
		assert_eq!(fridge_factor_for_option(6), 0.0);
	}
}
