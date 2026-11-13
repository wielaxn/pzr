//! The global functions of the climate: `getClimateManager()` and `getClimateMoon()` (spec/sim/live-start.md LS34).

use std::rc::Rc;

use pz_lua::MethodDef;

use crate::support::builder::ClassBuilder;
use crate::support::climate_objects::{ClimateObject, climate_object};
use crate::support::host::Host;

/// The global functions, as the methods of one throwaway class.
pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	ClassBuilder::new(host, "ClimateGlobals", "ClimateGlobals")
		.static_fn("getClimateManager", &[], "ClimateManager", |c| {
			climate_object(c.host, ClimateObject::Manager)
		})
		.static_fn("getClimateMoon", &[], "ClimateMoon", |c| {
			climate_object(c.host, ClimateObject::Moon)
		})
		.build()
		.statics
}
