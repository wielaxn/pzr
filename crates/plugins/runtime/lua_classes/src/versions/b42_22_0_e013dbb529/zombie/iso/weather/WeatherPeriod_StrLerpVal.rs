//! The Lua class `zombie.iso.weather.WeatherPeriod$StrLerpVal`: how a stage's strength is blended (the names the scripts read from the class table).

use std::rc::Rc;

use pz_lua::{ClassDef, Constant};

use crate::support::builder::ClassBuilder;
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.weather.WeatherPeriod$StrLerpVal";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let mut def = ClassBuilder::new(host, "StrLerpVal", LONG_NAME).build();
	for (name, number) in [("None", 0), ("Entry", 1), ("Target", 2), ("NextTarget", 3)] {
		def.constants.push((name.to_owned(), Constant::Number(f64::from(number))));
	}
	def
}
