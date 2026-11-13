//! The Lua class `java.text.SimpleDateFormat`: a date format made from a pattern, which writes a moment as text.
//!
//! The pattern letters are those of [`crate::logic::date_pattern`]; the language given with the pattern does not change the digits. The moment
//! is the number of milliseconds since 1970 that `Calendar.getInstance():getTime()` gives.

use std::rc::Rc;

use pz_lua::{ClassDef, ParamType, Return};

use crate::logic::date_pattern::format_date;
use crate::support::builder::ClassBuilder;
use crate::support::host::{Host, fail};
use crate::support::params::TEXT;

pub const LONG_NAME: &str = "java.text.SimpleDateFormat";
const CLASS_NAME: &str = "SimpleDateFormat";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, CLASS_NAME, LONG_NAME)
		.constructor(&[TEXT, ParamType::Object], make_format)
		.constructor(&[TEXT], make_format)
		// pzr:dev D162 a moment is written in UTC; the stock writes it in the time zone of the machine
		.method("format", &[ParamType::Object], "String", |c| {
			let millis =
				c.value_arg(0).and_then(|moment| moment.as_number()).unwrap_or_default() as i64;
			let raw = c.this_bits().ok_or_else(|| fail("a method called without an object"))?.raw;
			let pattern = c
				.host
				.client()
				.date_patterns
				.with_raw(c.lua(), raw, |pattern| pattern.clone())
				.ok_or_else(|| fail("the date format is not part of this client"))?;
			Ok(Return::Text(format_date(&pattern, millis)))
		})
		.build()
}

/// `new SimpleDateFormat(pattern)` and `new SimpleDateFormat(pattern, locale)`.
fn make_format(c: &crate::support::builder::Ctx<'_, '_>) -> Result<Return, pz_lua::Exception> {
	let pattern = c.text(0)?.to_owned();
	Ok(c.host.client().date_patterns.make(CLASS_NAME, pattern))
}
