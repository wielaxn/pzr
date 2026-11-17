//! The Lua class `zombie.iso.weather.ThunderStorm`: the thunder clouds of the storm stages (spec weather WP21).

use std::rc::Rc;

use pz_climate::thunder::thunder_event::ThunderEvent;
use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::climate_objects::{ClimateObject, change_climate, with_climate};
use crate::support::climate_weather::list_of_objects;
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, FLOAT, INT, nothing};

pub const LONG_NAME: &str = "zombie.iso.weather.ThunderStorm";

pub fn build(host: &Rc<Host>) -> ClassDef {
	ClassBuilder::new(host, "ThunderStorm", LONG_NAME)
		.method("triggerThunderEvent", &[INT, INT, BOOLEAN, BOOLEAN, BOOLEAN], "void", |c| {
			let event = ThunderEvent {
				x: c.float32(0),
				y: c.float32(1),
				strike: c.bool(2),
				lightning: c.bool(3),
				rumble: c.bool(4),
			};
			change_climate(c.host, |manager| manager.trigger_thunder_event(event))?;
			nothing()
		})
		.method("triggerThunderEvent", &[FLOAT, FLOAT, BOOLEAN, BOOLEAN, BOOLEAN], "void", |c| {
			let event = ThunderEvent {
				x: c.float32(0),
				y: c.float32(1),
				strike: c.bool(2),
				lightning: c.bool(3),
				rumble: c.bool(4),
			};
			change_climate(c.host, |manager| manager.trigger_thunder_event(event))?;
			nothing()
		})
		.method("getClouds", &[], "ArrayList", |c| {
			let count = with_climate(c.host, |manager| manager.thunder().clouds().len())?;
			list_of_objects(c, (0..count).map(|index| ClimateObject::ThunderCloud(index as u16)))
		})
		.method("HasActiveThunderClouds", &[], "boolean", |c| {
			Ok(Return::Bool(with_climate(c.host, |manager| manager.thunder().has_active_clouds())?))
		})
		.method("stopAllClouds", &[], "void", |c| {
			change_climate(c.host, |manager| manager.stop_thunder())?;
			nothing()
		})
		.method("isModifyingNight", &[], "boolean", |c| {
			Ok(Return::Bool(with_climate(c.host, |manager| manager.thunder().has_active_clouds())?))
		})
		.build()
}
