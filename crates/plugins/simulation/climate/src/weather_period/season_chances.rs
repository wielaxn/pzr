//! What each season makes of a front: the chances of the harsh kinds of weather and how long a period lasts (spec weather WP5).

use super::cloud_tint::CloudTint;

/// A winter day colder than this has no blizzard chance, in degrees (WP5).
const BLIZZARD_BELOW_DEGREES: f64 = 5.5;
const BLIZZARD_PER_DEGREE: f64 = 3.0;
const BLIZZARD_SCALE_CAP: f64 = 85.0;
const BLIZZARD_BASE_PERCENT: f64 = 25.0;
const BLIZZARD_COLD_BONUS_BELOW_DEGREES: f64 = 2.5;
const BLIZZARD_COLD_BONUS_PERCENT: f64 = 55.0;
const BLIZZARD_CAP_PERCENT: f64 = 95.0;
const WINTER_ID: u8 = 5;

/// The numbers of one season (the season ids 1 spring, 2 summer, 3 second summer, 4 autumn, 5 winter).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeasonChances {
	pub storm_percent: f32,
	pub tropical_percent: f32,
	/// The factor on every stage's length.
	pub length_factor: f32,
}

impl SeasonChances {
	/// The season table of WP5; an unknown id counts as summer.
	pub fn of_season(season_id: u8) -> SeasonChances {
		let (storm_percent, tropical_percent, length_factor) = match season_id {
			1 => (75.0, 10.0, 1.25),
			3 => (75.0, 80.0, 1.15),
			4 => (100.0, 25.0, 1.35),
			WINTER_ID => (10.0, 0.0, 1.0),
			_ => (60.0, 55.0, 1.0),
		};
		SeasonChances {
			storm_percent,
			tropical_percent,
			length_factor,
		}
	}
}

/// The chance in percent that a strong warm-to-cold front in this season is a blizzard, from the day's mean temperature.
pub fn blizzard_percent(
	season_id: u8,
	day_mean_temperature: f32,
) -> f32 {
	let mean = f64::from(day_mean_temperature);
	if season_id != WINTER_ID || mean >= BLIZZARD_BELOW_DEGREES {
		return 0.0;
	}
	let scaled =
		((BLIZZARD_BELOW_DEGREES - mean) * BLIZZARD_PER_DEGREE).clamp(0.0, BLIZZARD_SCALE_CAP);
	let cold_bonus = if mean < BLIZZARD_COLD_BONUS_BELOW_DEGREES {
		BLIZZARD_COLD_BONUS_PERCENT
	} else {
		0.0
	};
	(scaled + BLIZZARD_BASE_PERCENT + cold_bonus).min(BLIZZARD_CAP_PERCENT) as f32
}

/// The factor the `Rain` option puts on every stage's length (1 to 5).
pub fn rain_option_length_factor(rain_option: u8) -> f32 {
	match rain_option {
		1 => 0.5,
		2 => 0.75,
		4 => 1.25,
		5 => 1.5,
		_ => 1.0,
	}
}

/// The first colour pick of a season, from a draw of 0 to 100 (WP-C); a cold-to-warm front changes a reddish pick later.
pub fn season_tint(
	season_id: u8,
	draw_percent: f32,
) -> CloudTint {
	match season_id {
		1 if draw_percent < 75.0 => CloudTint::Greenish,
		1 => CloudTint::Blueish,
		2 if draw_percent < 25.0 => CloudTint::Greenish,
		2 => CloudTint::Reddish,
		3 => CloudTint::Reddish,
		4 if draw_percent < 50.0 => CloudTint::Reddish,
		4 if draw_percent < 75.0 => CloudTint::Purplish,
		4 => CloudTint::Blueish,
		WINTER_ID if draw_percent < 45.0 => CloudTint::Purplish,
		WINTER_ID => CloudTint::Blueish,
		_ => CloudTint::Reddish,
	}
}
