//! The season values a weather period reads for a date (spec weather WP5).

use pz_core::CalendarDate;

use super::season_fit::season_day;
use super::season_of_date::season_on;
use super::temperature_setting::TemperatureRange;
use crate::weather_period::period_generation::DaySeason;

/// The season id used when the erosion tables cannot be read: summer.
const FALLBACK_SEASON_ID: u8 = 2;

/// The season object the manager reads for a date: its id is that of the next day's place (measured: on the last day of a season the manager
/// already reads the next), the mean temperature is the date's own.
pub fn day_season(
	date: CalendarDate,
	temperature_setting: u8,
) -> DaySeason {
	let id = season_on(date, 1, temperature_setting).map_or(FALLBACK_SEASON_ID, |place| place.id);
	let mean =
		season_day(date, 0, TemperatureRange::for_setting(temperature_setting)).mean_temperature;
	DaySeason {
		id,
		mean_temperature: mean as f32,
	}
}
