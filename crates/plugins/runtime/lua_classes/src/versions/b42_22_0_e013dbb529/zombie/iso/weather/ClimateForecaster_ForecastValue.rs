//! The Lua class `zombie.iso.weather.ClimateForecaster$ForecastValue`: one quantity of a day forecast over the day, the night and all hours.

use std::rc::Rc;

use pz_climate::forecast::day_forecast::DayForecast;
use pz_climate::forecast::forecast_value::{ForecastValue, Spread};
use pz_lua::{ClassDef, Exception, Return};

use super::climate_forecaster_day_forecast::{
	CLOUDINESS, HUMIDITY, TEMPERATURE, WIND_DIRECTION, WIND_POWER,
};
use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::climate_objects::{ClimateObject, this_object};
use crate::support::climate_weather::read_day;
use crate::support::host::{Host, fail};

pub const LONG_NAME: &str = "zombie.iso.weather.ClimateForecaster$ForecastValue";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "ForecastValue", LONG_NAME);
	let b = spread_getters(b, "Day", |value| value.day);
	let b = spread_getters(b, "Night", |value| value.night);
	spread_getters(b, "Total", |value| value.total).build()
}

/// `getDayMin`, `getDayMean` and `getDayMax` (and the night's and the total's).
fn spread_getters(
	b: ClassBuilder,
	part: &'static str,
	pick: fn(&ForecastValue) -> Spread,
) -> ClassBuilder {
	let getter = |b: ClassBuilder, suffix: &str, field: fn(Spread) -> f32| {
		b.method(&format!("get{part}{suffix}"), &[], "float", move |c| {
			Ok(Return::Float(field(pick(&value_of(c)?))))
		})
	};
	let b = getter(b, "Min", |spread| spread.min);
	let b = getter(b, "Mean", |spread| spread.mean);
	getter(b, "Max", |spread| spread.max)
}

fn value_of(c: &Ctx<'_, '_>) -> Result<ForecastValue, Exception> {
	let ClimateObject::ForecastValue(_, quantity) = this_object(c)? else {
		return Err(fail("the object is not a forecast value"));
	};
	read_day(c, |day: &DayForecast| match quantity {
		TEMPERATURE => day.temperature,
		HUMIDITY => day.humidity,
		WIND_DIRECTION => day.wind_direction,
		WIND_POWER => day.wind_power,
		CLOUDINESS => day.cloudiness,
		_ => ForecastValue::default(),
	})
}
