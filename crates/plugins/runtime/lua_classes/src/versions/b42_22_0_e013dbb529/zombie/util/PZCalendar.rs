//! The Lua class `zombie.util.PZCalendar`.
//!
//! The calendar of the game clock, read by field number (spec oracle-capabilities O8, O9), and the calendar of the wall clock
//! (`Calendar.getInstance()`), which gives the moment it was made.

use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::params::INT;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.util.PZCalendar";

/// The wall clock now, in milliseconds since 1970-01-01 00:00:00 UTC.
fn wall_clock_millis() -> i64 {
	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map_or(0, |since| i64::try_from(since.as_millis()).unwrap_or(i64::MAX))
}

/// K6: the clock's calendar object, read by field number.
pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "PZCalendar", LONG_NAME)
		.static_fn("getInstance", &[], "PZCalendar", |c| {
			let world = c.host.world()?;
			Ok(c.host.object(&world, Target::WallCalendar(wall_clock_millis())))
		})
		// pzr:dev D161 the moment `getTime` gives is a number of milliseconds since 1970 (the stock gives a date object whose own members the Lua cannot reach)
		.method("getTime", &[], "long", |c| match c.this()? {
			Target::WallCalendar(millis) => Ok(Return::Int(millis)),
			_ => Err(fail("not a calendar of the wall clock")),
		})
		.method("get", &[INT], "int", |c| {
			let Target::Calendar(day) = c.this()? else {
				return Err(fail("not a calendar"));
			};
			let field = c.int32(0);
			day.calendar_fields()
				.get(field)
				.map(|value| Return::Int(i64::from(value)))
				.ok_or_else(|| fail(format!("calendar field {field} is not supported")))
		})
		.build()
}
