//! The Lua class `zombie.iso.weather.ClimateForecaster$DayForecast`: the forecast of one day (spec weather WP14).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::climate_objects::{ClimateObject, climate_object, this_object};
use crate::support::climate_weather::{list_of_ints, read_day};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.weather.ClimateForecaster$DayForecast";

/// The five quantities of a day, as the number a `ForecastValue` object holds.
pub const TEMPERATURE: u8 = 0;
pub const HUMIDITY: u8 = 1;
pub const WIND_DIRECTION: u8 = 2;
pub const WIND_POWER: u8 = 3;
pub const CLOUDINESS: u8 = 4;

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "DayForecast", LONG_NAME);
	let b = quantities(b);
	let b = weather(b);
	flags(b).build()
}

fn quantity(
	b: ClassBuilder,
	name: &str,
	number: u8,
) -> ClassBuilder {
	b.method(name, &[], "ForecastValue", move |c| {
		let ClimateObject::Forecast(offset) = this_object(c)? else {
			return Ok(Return::Null);
		};
		climate_object(c.host, ClimateObject::ForecastValue(offset, number))
	})
}

fn quantities(b: ClassBuilder) -> ClassBuilder {
	let b = quantity(b, "getTemperature", TEMPERATURE);
	let b = quantity(b, "getHumidity", HUMIDITY);
	let b = quantity(b, "getWindDirection", WIND_DIRECTION);
	let b = quantity(b, "getWindPower", WIND_POWER);
	quantity(b, "getCloudiness", CLOUDINESS)
}

fn weather(b: ClassBuilder) -> ClassBuilder {
	b.method("isWeatherStarts", &[], "boolean", |c| {
		Ok(Return::Bool(read_day(c, |day| day.weather_starts)?))
	})
	.method("getWeatherStartTime", &[], "float", |c| {
		Ok(Return::Float(read_day(c, |day| day.weather_start_hour)?))
	})
	.method("getWeatherEndTime", &[], "float", |c| {
		Ok(Return::Float(read_day(c, |day| day.weather_end_hour)?))
	})
	.method("getWeatherStages", &[], "ArrayList", |c| {
		let ids = read_day(c, |day| day.stage_ids.clone())?;
		Ok(list_of_ints(c, ids))
	})
	.method("getWeatherOverlap", &[], "DayForecast", |c| {
		let ClimateObject::Forecast(offset) = this_object(c)? else {
			return Ok(Return::Null);
		};
		if read_day(c, |day| day.weather_overlap)? {
			climate_object(c.host, ClimateObject::Forecast(offset - 1))
		} else {
			Ok(Return::Null)
		}
	})
	.method("getWeatherPeriod", &[], "WeatherPeriod", |c| {
		let ClimateObject::Forecast(offset) = this_object(c)? else {
			return Ok(Return::Null);
		};
		if read_day(c, |day| day.period.is_some())? {
			climate_object(c.host, ClimateObject::ForecastPeriod(offset))
		} else {
			Ok(Return::Null)
		}
	})
	// pzr:dev D763 the day's name is written with the English word for "Day", whatever the game's language
	.method("getName", &[], "String", |c| {
		let date = read_day(c, |day| day.date)?;
		Ok(Return::Text(format!("Day: {} - {} - {}", date.year, date.month + 1, date.day + 1)))
	})
	.method("getDawn", &[], "float", |c| Ok(Return::Float(read_day(c, |day| day.dawn)?)))
	.method("getDusk", &[], "float", |c| Ok(Return::Float(read_day(c, |day| day.dusk)?)))
	.method("getDayLightHours", &[], "float", |c| {
		Ok(Return::Float(read_day(c, |day| day.daylight_hours())?))
	})
	.method("getAirFrontString", &[], "String", |c| {
		let warm = read_day(c, |day| day.warm_air_front)?;
		Ok(Return::Text(
			if warm {
				"WARM"
			} else {
				"COLD"
			}
			.to_owned(),
		))
	})
	.method("getAirFront", &[], "float", |c| Ok(Return::Float(read_day(c, |day| day.air_front)?)))
}

fn flags(b: ClassBuilder) -> ClassBuilder {
	b.method("isHasFog", &[], "boolean", |c| Ok(Return::Bool(read_day(c, |day| day.fog.has_fog)?)))
		.method("getFogStrength", &[], "float", |c| {
			Ok(Return::Float(read_day(c, |day| day.fog.strength)?))
		})
		.method("getFogDuration", &[], "float", |c| {
			Ok(Return::Float(read_day(c, |day| day.fog.duration_hours)?))
		})
		.method("isChanceOnSnow", &[], "boolean", |c| {
			Ok(Return::Bool(read_day(c, |day| day.has_snow)?))
		})
		.method("isHasHeavyRain", &[], "boolean", |c| {
			Ok(Return::Bool(read_day(c, |day| day.has_heavy_rain)?))
		})
		.method("isHasStorm", &[], "boolean", |c| {
			Ok(Return::Bool(read_day(c, |day| day.has_storm)?))
		})
		.method("isHasTropicalStorm", &[], "boolean", |c| {
			Ok(Return::Bool(read_day(c, |day| day.has_tropical)?))
		})
		.method("isHasBlizzard", &[], "boolean", |c| {
			Ok(Return::Bool(read_day(c, |day| day.has_blizzard)?))
		})
}
