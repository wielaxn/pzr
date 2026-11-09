//! The Lua class `zombie.util.PZCalendar`.
//!
//! `GameTime`: the clock and the update multiplier a script can read and write (spec oracle-capabilities O8, O9).

use std::rc::Rc;

use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::params::INT;
use crate::support::target::Target;

pub const LONG_NAME: &str = "zombie.util.PZCalendar";

/// K6: the clock's calendar object, read by field number.
pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "PZCalendar", LONG_NAME)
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
