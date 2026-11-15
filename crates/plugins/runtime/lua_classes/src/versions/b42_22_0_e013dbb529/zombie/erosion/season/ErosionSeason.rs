//! The Lua class `zombie.erosion.season.ErosionSeason`: the season object of a day: its season, how far into it the day is, and the day's dawn,
//! dusk and temperature (spec/data/erosion.md R40 to R44 for the season and its days, spec/sim/calendar-climate.md C3 for the day's values).

use std::rc::Rc;

use pz_climate::logic::season_of_date::{SeasonPlace, season_on};
use pz_core::CalendarDate;
use pz_lua::{ClassDef, Constant, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::climate_objects::{ClimateObject, this_object, with_climate};
use crate::support::host::{Host, fail};
use crate::support::params::INT;

pub const LONG_NAME: &str = "zombie.erosion.season.ErosionSeason";
/// The latitude the day's values come from, in degrees, and the days the hottest day lags the summer solstice (spec calendar-climate C3).
const LATITUDE_DEGREES: f32 = 38.0;
const SEASON_LAG_DAYS: f32 = 31.0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "ErosionSeason", LONG_NAME);
	let b = day_values(b);
	let b = season_of_the_day(b);
	with_constants(b.build())
}

/// The season object's day: the clock's date moved by the object's offset.
fn offset_of(c: &Ctx<'_, '_>) -> Result<i32, Exception> {
	match this_object(c)? {
		ClimateObject::Season(offset) => Ok(offset),
		_ => Err(fail("the object is not a season")),
	}
}

fn clock_date(c: &Ctx<'_, '_>) -> Result<CalendarDate, Exception> {
	Ok(c.host.world()?.clock().date())
}

/// The season values of the object's day, read through `read`.
fn read_day<R>(
	c: &Ctx<'_, '_>,
	read: impl FnOnce(&pz_climate::logic::season_day::SeasonDay) -> R,
) -> Result<R, Exception> {
	let offset = offset_of(c)?;
	let date = clock_date(c)?;
	with_climate(c.host, |manager| read(&manager.season_day(date, offset)))
}

fn day_values(b: ClassBuilder) -> ClassBuilder {
	b.method("getDawn", &[], "float", |c| Ok(Return::Float(read_day(c, |d| d.dawn as f32)?)))
		.method("getDusk", &[], "float", |c| Ok(Return::Float(read_day(c, |d| d.dusk as f32)?)))
		.method("getDaylight", &[], "float", |c| {
			Ok(Return::Float(read_day(c, |d| d.daylight_hours() as f32)?))
		})
		.method("getDayHighNoon", &[], "float", |c| {
			Ok(Return::Float(read_day(c, |d| d.high_noon as f32)?))
		})
		.method("getHighNoon", &[], "float", |c| {
			Ok(Return::Float(read_day(c, |d| d.high_noon as f32)?))
		})
		.method("getDayMeanTemperature", &[], "float", |c| {
			Ok(Return::Float(read_day(c, |d| d.mean_temperature as f32)?))
		})
		.method("getCurDayPercent", &[], "float", |c| {
			Ok(Return::Float(read_day(c, |d| d.day_share as f32)?))
		})
		.method("getLat", &[], "float", |_| Ok(Return::Float(LATITUDE_DEGREES)))
		.method("getSeasonLag", &[], "float", |_| Ok(Return::Float(SEASON_LAG_DAYS)))
}

/// The season the object's day is in and how far into it.
fn season_of_the_day(b: ClassBuilder) -> ClassBuilder {
	b.method("getSeason", &[], "int", |c| Ok(Return::Int(i64::from(season_here(c)?.id))))
		.method("getSeasonDay", &[], "int", |c| Ok(Return::Int(i64::from(season_here(c)?.day))))
		.method("getSeasonDays", &[], "int", |c| Ok(Return::Int(i64::from(season_here(c)?.length))))
		.method("isSeason", &[INT], "boolean", |c| {
			Ok(Return::Bool(i64::from(season_here(c)?.id) == c.int(0)))
		})
}

fn season_here(c: &Ctx<'_, '_>) -> Result<SeasonPlace, Exception> {
	let (offset, date) = (offset_of(c)?, clock_date(c)?);
	let temperature = with_climate(c.host, |manager| manager.settings().temperature)?;
	season_on(date, offset, temperature).ok_or_else(|| fail("the season tables are not available"))
}

/// The season numbers (spec/data/erosion.md R40).
fn with_constants(mut def: ClassDef) -> ClassDef {
	let ids = [
		("SEASON_SPRING", 1.0),
		("SEASON_SUMMER", 2.0),
		("SEASON_AUTUMN", 4.0),
		("SEASON_WINTER", 5.0),
	];
	def.constants.extend(ids.map(|(name, id)| (name.to_owned(), Constant::Number(id))));
	def
}
