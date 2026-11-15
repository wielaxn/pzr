//! The Lua class `zombie.iso.weather.WeatherPeriod`: the spell of rain, wind and cold laid on the natural climate. No generator is built
//! (deviation D263), so no period runs and its strengths are 0; the cloud colours the shipped scripts set are kept.

use std::rc::Rc;

use pz_climate::types::color_slot::ColorSlot;
use pz_lua::{ClassDef, Return};

use crate::support::builder::ClassBuilder;
use crate::support::climate_objects::{ClimateObject, climate_object, with_climate};
use crate::support::host::Host;

pub const LONG_NAME: &str = "zombie.iso.weather.WeatherPeriod";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "WeatherPeriod", LONG_NAME);
	let b = cloud_colours(b);
	let b = state(b);
	b.build()
}

fn cloud_colour(
	b: ClassBuilder,
	name: &str,
	slot: ColorSlot,
) -> ClassBuilder {
	b.method(name, &[], "ClimateColorInfo", move |c| {
		climate_object(c.host, ClimateObject::ColorInfo(slot))
	})
}

fn cloud_colours(b: ClassBuilder) -> ClassBuilder {
	let b = cloud_colour(b, "getCloudColorReddish", ColorSlot::CloudReddish);
	let b = cloud_colour(b, "getCloudColorGreenish", ColorSlot::CloudGreenish);
	let b = cloud_colour(b, "getCloudColorBlueish", ColorSlot::CloudBlueish);
	let b = cloud_colour(b, "getCloudColorPurplish", ColorSlot::CloudPurplish);
	let b = cloud_colour(b, "getCloudColorTropical", ColorSlot::CloudTropical);
	cloud_colour(b, "getCloudColorBlizzard", ColorSlot::CloudBlizzard)
}

/// Whether a spell runs and how strong it is; the kinds of spell are all "no" while none runs.
fn state(b: ClassBuilder) -> ClassBuilder {
	let b = b
		.method("isRunning", &[], "boolean", |c| {
			Ok(Return::Bool(with_climate(c.host, |m| m.weather().is_running())?))
		})
		.method("getTotalStrength", &[], "float", |c| {
			Ok(Return::Float(with_climate(c.host, |m| m.weather().total_strength())?))
		})
		.method("getCurrentStrength", &[], "float", |c| {
			Ok(Return::Float(with_climate(c.host, |m| m.weather().current_strength())?))
		});
	[
		"hasStorm",
		"hasBlizzard",
		"hasTropical",
		"hasHeavyRain",
		"isThunderStorm",
		"isTropicalStorm",
		"isBlizzard",
	]
	.into_iter()
	.fold(b, |b, name| b.method(name, &[], "boolean", |_| Ok(Return::Bool(false))))
}
