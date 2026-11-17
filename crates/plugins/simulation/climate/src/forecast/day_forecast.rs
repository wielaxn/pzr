//! The forecast of one day (`DayForecast`).

use pz_core::CalendarDate;

use super::forecast_value::ForecastValue;
use crate::fog::fog_day::FogDay;
use crate::weather_period::running_period::WeatherPeriod;

/// What the forecast says about one day.
#[derive(Debug, Clone, PartialEq)]
pub struct DayForecast {
	/// The day's place in the forecast: -10 to 29 days from today.
	pub offset: i32,
	pub date: CalendarDate,
	pub temperature: ForecastValue,
	pub humidity: ForecastValue,
	pub wind_direction: ForecastValue,
	pub wind_power: ForecastValue,
	pub cloudiness: ForecastValue,
	pub fog: FogDay,
	pub dawn: f32,
	pub dusk: f32,
	/// Whether the air mass is not negative at the day's first hour ("WARM").
	pub warm_air_front: bool,
	pub air_front: f32,
	/// The period that starts on this day, as a dummy (`getWeatherPeriod`).
	pub period: Option<WeatherPeriod>,
	pub weather_starts: bool,
	/// The hours of the day at which the weather starts and ends; 24 when it lasts past the day.
	pub weather_start_hour: f32,
	pub weather_end_hour: f32,
	/// A period that began on an earlier day is still running at the start of the day.
	pub weather_overlap: bool,
	pub stage_ids: Vec<i32>,
	pub has_snow: bool,
	pub has_heavy_rain: bool,
	pub has_storm: bool,
	pub has_tropical: bool,
	pub has_blizzard: bool,
}

impl DayForecast {
	pub fn daylight_hours(&self) -> f32 {
		self.dusk - self.dawn
	}
}
