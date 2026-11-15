//! The Lua class `zombie.iso.weather.ClimateManager$DayInfo`: one day around today: its date and its season.

use std::rc::Rc;

use pz_core::CalendarDate;
use pz_lua::{ClassDef, Exception, Return};

use crate::support::builder::{ClassBuilder, Ctx};
use crate::support::climate_objects::{ClimateObject, climate_object, this_object};
use crate::support::host::{Host, fail};

pub const LONG_NAME: &str = "zombie.iso.weather.ClimateManager$DayInfo";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "DayInfo", LONG_NAME)
		.method("getSeason", &[], "ErosionSeason", |c| {
			climate_object(c.host, ClimateObject::Season(offset_of(c)?))
		})
		.method("getYear", &[], "int", |c| Ok(Return::Int(i64::from(date_of(c)?.year))))
		.method("getMonth", &[], "int", |c| Ok(Return::Int(i64::from(date_of(c)?.month))))
		.method("getDay", &[], "int", |c| Ok(Return::Int(i64::from(date_of(c)?.day))))
		.build()
}

fn offset_of(c: &Ctx<'_, '_>) -> Result<i32, Exception> {
	match this_object(c)? {
		ClimateObject::Day(offset) => Ok(offset),
		_ => Err(fail("the object is not a day")),
	}
}

/// The date of the day: the clock's date moved by the day's offset (a day past the month's end rolls into the next, K3).
fn date_of(c: &Ctx<'_, '_>) -> Result<CalendarDate, Exception> {
	let offset = offset_of(c)?;
	let mut date = c.host.world()?.clock().date();
	for _ in 0..offset.max(0) {
		date.next_day();
	}
	if offset < 0 {
		date = previous_day(date);
	}
	Ok(date)
}

fn previous_day(mut date: CalendarDate) -> CalendarDate {
	if date.day > 0 {
		date.day -= 1;
		return date;
	}
	if date.month == 0 {
		date.year -= 1;
		date.month = 11;
	} else {
		date.month -= 1;
	}
	date.day = date.days_in_month() - 1;
	date
}
