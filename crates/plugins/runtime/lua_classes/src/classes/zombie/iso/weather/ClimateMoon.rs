//! The Lua class `zombie.iso.weather.ClimateMoon`: the moon's phase on the clock's date (spec/render/lighting-sky.md: the moon float runs 0, 0.25,
//! 0.5, 0.75, 1 over the eight phases). The phase is found from the lunar cycle (deviation D283).

use std::rc::Rc;

use pz_climate::logic::moon_phase::moon_phase_index;
use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::climate_objects::{ClimateObject, climate_object, with_climate};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.weather.ClimateMoon";
const CLASS_NAME: &str = "ClimateMoon";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, CLASS_NAME, LONG_NAME)
		.static_fn("getInstance", &[], CLASS_NAME, |c| climate_object(c.host, ClimateObject::Moon))
		.method("getMoonFloat", &[], "float", |c| {
			let date = c.host.world()?.clock().date();
			Ok(Return::Float(with_climate(c.host, |manager| manager.moon_float(date))?))
		})
		// pzr:dev D283 the phase number counts the eight phases from the new moon (0) to the waning crescent (7)
		.method("getCurrentMoonPhase", &[], "int", |c| {
			let date = c.host.world()?.clock().date();
			Ok(Return::Int(moon_phase_index(date) as i64))
		})
		.build()
}
