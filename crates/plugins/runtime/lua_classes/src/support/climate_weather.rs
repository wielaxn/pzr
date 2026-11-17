//! What the weather classes share: reading a weather period (the world's or a forecast day's), a day forecast and the thunder storm of the
//! world's manager, and making the objects and lists they return (spec weather, Lua-visible API).

use pz_climate::ClimateManager;
use pz_climate::forecast::day_forecast::DayForecast;
use pz_climate::weather_period::running_period::WeatherPeriod;
use pz_climate::weather_period::weather_event::PeriodRef;
use pz_lua::{Exception, Return, Value};

use super::builder::Ctx;
use super::climate_objects::{ClimateObject, this_object};
use super::host::fail;
use super::target::Target;

/// The Lua object of a climate object, as a value.
pub fn value_of(
	c: &Ctx<'_, '_>,
	object: ClimateObject,
) -> Result<Value, Exception> {
	c.lua().make_object(c.host.bits_of(Target::Climate(object)), object.class_name()).map_err(fail)
}

/// A list of climate objects.
pub fn list_of_objects(
	c: &Ctx<'_, '_>,
	objects: impl IntoIterator<Item = ClimateObject>,
) -> Result<Return, Exception> {
	let values =
		objects.into_iter().map(|object| value_of(c, object)).collect::<Result<Vec<_>, _>>()?;
	Ok(c.host.client().lists.make("ArrayList", values))
}

/// A list of whole numbers.
pub fn list_of_ints(
	c: &Ctx<'_, '_>,
	numbers: impl IntoIterator<Item = i32>,
) -> Return {
	let values = numbers.into_iter().map(|number| Value::Number(f64::from(number))).collect();
	c.host.client().lists.make("ArrayList", values)
}

/// Which period the object the call was made on stands for.
pub fn period_source(c: &Ctx<'_, '_>) -> Result<PeriodRef, Exception> {
	match this_object(c)? {
		ClimateObject::Weather => Ok(PeriodRef::Real),
		ClimateObject::ForecastPeriod(offset) => Ok(PeriodRef::Forecast(offset)),
		ClimateObject::Stage(period, _) => Ok(period),
		_ => Err(fail("the object is not a weather period")),
	}
}

/// The period of a source in a manager; a forecast day without a period gives none.
pub fn period_in(
	manager: &ClimateManager,
	source: PeriodRef,
) -> Option<&WeatherPeriod> {
	match source {
		PeriodRef::Real => Some(manager.weather()),
		PeriodRef::Forecast(offset) => {
			manager.forecaster().day(offset).and_then(|day| day.period.as_ref())
		}
	}
}

/// Reads the period the call was made on, with the world age in hours. A forecast day with no period reads as an empty one.
pub fn read_period<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&WeatherPeriod, f64) -> R,
) -> Result<R, Exception> {
	let source = period_source(c)?;
	let age = c.host.world()?.clock().age_hours();
	super::climate_objects::with_climate(c.host, |manager| match period_in(manager, source) {
		Some(period) => read(period, age),
		None => read(&WeatherPeriod::default(), age),
	})
}

/// Reads the forecast of the day the call was made on.
pub fn read_day<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&DayForecast) -> R,
) -> Result<R, Exception> {
	let offset = match this_object(c)? {
		ClimateObject::Forecast(offset) | ClimateObject::ForecastValue(offset, _) => offset,
		_ => return Err(fail("the object is not a day forecast")),
	};
	super::climate_objects::with_climate(c.host, |manager| {
		manager.forecaster().day(offset).map(read)
	})?
	.ok_or_else(|| fail("the forecast has no such day"))
}

/// Whether the object a call got as its argument is the same climate object as the one the call was made on.
pub fn is_same_object(c: &Ctx<'_, '_>) -> Result<bool, Exception> {
	let this = c.this()?;
	Ok(c.target_arg(0)?.is_some_and(|other| other == this))
}
