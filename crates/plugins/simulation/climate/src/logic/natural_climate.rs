//! The natural climate of a moment (spec calendar-climate C2 and C4): the air mass, the temperature, the night, the daylight, the wind, the
//! humidity and the cloud, as functions of the world age, the hour, the day's season values and the world's noise offsets. No weather period
//! is in it: precipitation and fog are not natural channels here.

use super::hump::{cosine_blend, hump_between_hours};
use super::noise_offsets::NoiseOffsets;
use super::season_day::SeasonDay;
use super::simplex_noise::simplex_noise;
use super::tunables::*;

const HOURS_PER_DAY: f64 = 24.0;
const DEGREES_PER_TURN: f64 = 360.0;

/// What the natural climate is worked out from.
#[derive(Debug, Clone, Copy)]
pub struct NaturalInputs {
	pub offsets: NoiseOffsets,
	/// The world age in hours (spec oracle-capabilities O9).
	pub age_hours: f64,
	pub hour_of_day: f64,
	pub today: SeasonDay,
	pub tomorrow: SeasonDay,
	/// The sandbox `Rain` option, 1 to 5; it sets the noise period of the air mass.
	pub rain_option: u8,
	/// The fog intensity the humidity adds to (0 while no fog is modelled).
	pub fog_intensity: f64,
}

/// The natural channels of a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NaturalClimate {
	pub air_mass: f64,
	pub air_mass_temperature: f64,
	pub base_temperature: f64,
	pub temperature: f64,
	pub night_strength: f64,
	pub daylight_strength: f64,
	pub wind_intensity: f64,
	pub wind_angle_degrees: f64,
	pub wind_angle_intensity: f64,
	pub humidity: f64,
	pub cloud_intensity: f64,
}

/// C2: the hours per unit of air-mass noise for a `Rain` option.
pub fn air_mass_period(rain_option: u8) -> f64 {
	let option = if (1..=5).contains(&rain_option) {
		rain_option
	} else {
		DEFAULT_RAIN_OPTION
	};
	AIR_MASS_PERIOD_HOURS[usize::from(option - 1)]
}

/// C2: the air mass at a world age.
pub fn air_mass(
	offsets: &NoiseOffsets,
	age_hours: f64,
	rain_option: u8,
) -> f64 {
	simplex_noise(offsets.a, age_hours / air_mass_period(rain_option))
}

/// C2: the air-mass temperature, the air mass of 48 hours earlier.
pub fn air_mass_temperature(
	offsets: &NoiseOffsets,
	age_hours: f64,
	rain_option: u8,
) -> f64 {
	air_mass(offsets, age_hours - AIR_MASS_TEMPERATURE_LAG_HOURS, rain_option)
}

/// C4.1: the day's mean temperature blended from today's to tomorrow's through the day, plus the air mass's share.
pub fn base_temperature(
	hour_of_day: f64,
	today: &SeasonDay,
	tomorrow: &SeasonDay,
	air_mass_temperature: f64,
) -> f64 {
	cosine_blend(hour_of_day / HOURS_PER_DAY, today.mean_temperature, tomorrow.mean_temperature)
		+ AIR_MASS_TEMPERATURE_WEIGHT * air_mass_temperature
}

/// C4.2: the base temperature with the sun's lag: cooler by day's missing warmth and by the night's cold.
pub fn lagged_temperature(
	base: f64,
	hour_of_day: f64,
	today: &SeasonDay,
) -> f64 {
	let warm_from = today.dawn + AIR_LAG_BEHIND_SUN_HOURS;
	let cold_from = wrap_hour(today.dusk + AIR_LAG_BEHIND_SUN_HOURS);
	let day_lag = hump_between_hours(hour_of_day, warm_from, cold_from);
	let night_lag = hump_between_hours(hour_of_day, cold_from, warm_from);
	base + TEMPERATURE_BASE_LIFT - DAY_LAG_COOLING * (1.0 - day_lag) - NIGHT_LAG_COOLING * night_lag
}

fn wrap_hour(hour: f64) -> f64 {
	if hour >= HOURS_PER_DAY {
		hour - HOURS_PER_DAY
	} else {
		hour
	}
}

/// C4.3: the night strength.
pub fn night_strength(
	hour_of_day: f64,
	today: &SeasonDay,
) -> f64 {
	(NIGHT_PER_HUMP * hump_between_hours(hour_of_day, today.dusk, today.dawn)).clamp(0.0, 1.0)
}

/// The share of the day's length that is past, 0 to 1.
fn blended_day_share(
	hour_of_day: f64,
	today: &SeasonDay,
	tomorrow: &SeasonDay,
) -> f64 {
	let past = hour_of_day / HOURS_PER_DAY;
	(1.0 - past) * today.day_share + past * tomorrow.day_share
}

/// C4.4: the daylight strength.
pub fn daylight_strength(
	night: f64,
	day_share: f64,
	wind_intensity: f64,
) -> f64 {
	(1.0 - night) * (1.0 - DAY_SHARE_DIMMING * day_share - WIND_DIMMING * wind_intensity)
}

/// C4.5: the wind intensity.
pub fn wind_intensity(
	offsets: &NoiseOffsets,
	age_hours: f64,
	air_mass_temperature: f64,
	day_share: f64,
) -> f64 {
	let gusts = (simplex_noise(age_hours / WIND_NOISE_PERIOD_HOURS, offsets.a) + 1.0) / 2.0;
	let calm_air = 1.0 - (air_mass_temperature + 1.0) / 2.0;
	WIND_CEILING * gusts * calm_air * (1.0 - WIND_DAY_SHARE_DAMPING * day_share)
}

/// C4.5: the wind's direction in degrees.
pub fn wind_angle_degrees(
	offsets: &NoiseOffsets,
	age_hours: f64,
) -> f64 {
	DEGREES_PER_TURN * (simplex_noise(age_hours / WIND_NOISE_PERIOD_HOURS, offsets.d) + 1.0) / 2.0
}

/// C4.5: the wind angle's intensity, -1 to 1.
pub fn wind_angle_intensity(
	offsets: &NoiseOffsets,
	age_hours: f64,
) -> f64 {
	simplex_noise(age_hours / WIND_ANGLE_INTENSITY_PERIOD_HOURS, offsets.b)
}

/// C4.6: the humidity.
pub fn humidity(
	offsets: &NoiseOffsets,
	age_hours: f64,
	rain_option: u8,
	temperature: f64,
	fog_intensity: f64,
) -> f64 {
	let damp = (1.0 + simplex_noise(offsets.c, age_hours / air_mass_period(rain_option))) / 2.0;
	let warmth = (1.0 - (HUMIDITY_REFERENCE_TEMPERATURE - temperature) / HUMIDITY_TEMPERATURE_SPAN)
		.clamp(0.0, 1.0);
	(damp * warmth + FOG_HUMIDITY_WEIGHT * fog_intensity).min(1.0)
}

/// C4.7 (source only): the cloud follows the wind and thins at night.
pub fn cloud_intensity(
	wind_intensity: f64,
	night_strength: f64,
) -> f64 {
	(CLOUD_PER_WIND * wind_intensity).clamp(0.0, 1.0) * (1.0 - NIGHT_CLOUD_DIMMING * night_strength)
}

/// The natural channels of a moment.
pub fn natural_climate(inputs: &NaturalInputs) -> NaturalClimate {
	let NaturalInputs {
		offsets,
		age_hours,
		hour_of_day,
		today,
		tomorrow,
		rain_option,
		fog_intensity,
	} = *inputs;
	let air = air_mass(&offsets, age_hours, rain_option);
	let air_temperature = air_mass_temperature(&offsets, age_hours, rain_option);
	let base = base_temperature(hour_of_day, &today, &tomorrow, air_temperature);
	let temperature = lagged_temperature(base, hour_of_day, &today);
	let night = night_strength(hour_of_day, &today);
	let share = blended_day_share(hour_of_day, &today, &tomorrow);
	let wind = wind_intensity(&offsets, age_hours, air_temperature, share);
	NaturalClimate {
		air_mass: air,
		air_mass_temperature: air_temperature,
		base_temperature: base,
		temperature,
		night_strength: night,
		daylight_strength: daylight_strength(night, share, wind),
		wind_intensity: wind,
		wind_angle_degrees: wind_angle_degrees(&offsets, age_hours),
		wind_angle_intensity: wind_angle_intensity(&offsets, age_hours),
		humidity: humidity(&offsets, age_hours, rain_option, temperature, fog_intensity),
		cloud_intensity: cloud_intensity(wind, night),
	}
}
