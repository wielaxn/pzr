//! The Lua class `zombie.iso.weather.ClimateForecaster`: the forecast of the next days (spec weather WP14).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::climate_objects::{ClimateObject, climate_object, with_climate};
use crate::support::climate_weather::list_of_objects;
use crate::support::host::Host;
use crate::support::params::INT;

pub const LONG_NAME: &str = "zombie.iso.weather.ClimateForecaster";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ClimateForecaster", LONG_NAME)
		.method("getForecast", &[INT], "DayForecast", |c| {
			let offset = c.int32(0);
			let exists =
				with_climate(c.host, |manager| manager.forecaster().day(offset).is_some())?;
			if exists {
				climate_object(c.host, ClimateObject::Forecast(offset))
			} else {
				Ok(Return::Null)
			}
		})
		.method("getForecast", &[], "DayForecast", |c| {
			climate_object(c.host, ClimateObject::Forecast(0))
		})
		.method("getForecasts", &[], "ArrayList", |c| {
			let offsets: Vec<i32> = with_climate(c.host, |manager| {
				manager.forecaster().days().map(|day| day.offset).collect()
			})?;
			list_of_objects(c, offsets.into_iter().map(ClimateObject::Forecast))
		})
		.method("getDaysTillFirstWeather", &[], "int", |c| {
			Ok(Return::Int(i64::from(with_climate(c.host, |manager| {
				manager.forecaster().days_till_first_weather()
			})?)))
		})
		.build()
}
