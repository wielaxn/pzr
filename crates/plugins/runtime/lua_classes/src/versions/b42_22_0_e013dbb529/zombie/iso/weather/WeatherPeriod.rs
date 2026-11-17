//! The Lua class `zombie.iso.weather.WeatherPeriod`: the spell of rain, wind and cold laid on the natural climate (spec weather, Lua-visible API).
//! The object is the world's own period or the dummy period of a forecast day.

use std::rc::Rc;

use pz_climate::types::color_slot::ColorSlot;
use pz_climate::weather_period::front_strength::FRONT_STRENGTH_THRESHOLD;
use pz_climate::weather_period::period_channels::MAX_TEMPERATURE_INFLUENCE;
use pz_climate::weather_period::stage_kind::StageKind;
use pz_lua::{ClassDef, Constant, ParamType, Return};

use crate::support::builder::ClassBuilder;
use crate::support::climate_objects::{ClimateObject, change_climate, climate_object};
use crate::support::climate_weather::{is_same_object, list_of_objects, read_period};
use crate::support::host::Host;
use crate::support::params::{DOUBLE, nothing};

pub const LONG_NAME: &str = "zombie.iso.weather.WeatherPeriod";

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, "WeatherPeriod", LONG_NAME);
	let b = cloud_colours(b);
	let b = state(b);
	let b = kinds(b);
	let b = stages(b);
	let b = controls(b);
	with_constants(b.build())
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
	let b = cloud_colour(b, "getCloudColorBlizzard", ColorSlot::CloudBlizzard);
	b.method("getCloudColor", &[], "ClimateColorInfo", |c| {
		let tint = read_period(c, |period, _| period.tint())?;
		climate_object(c.host, ClimateObject::ColorInfo(tint.slot()))
	})
}

/// The numbers of the period: its strength, its noise, its rain, its place in its stages.
fn state(b: ClassBuilder) -> ClassBuilder {
	b.method("isRunning", &[], "boolean", |c| {
		Ok(Return::Bool(read_period(c, |period, _| period.is_running())?))
	})
	.method("getDuration", &[], "double", |c| {
		Ok(Return::Double(read_period(c, |period, _| period.duration_hours())?))
	})
	.method("getTotalStrength", &[], "float", |c| {
		Ok(Return::Float(read_period(c, |period, _| period.front_strength())?))
	})
	.method("getCurrentStrength", &[], "float", |c| {
		Ok(Return::Float(read_period(c, |period, _| period.current_strength())?))
	})
	.method("getRainThreshold", &[], "float", |c| {
		Ok(Return::Float(read_period(c, |period, _| period.rain_threshold())?))
	})
	.method("getWeatherNoise", &[], "float", |c| {
		Ok(Return::Float(read_period(c, |period, _| period.weather_noise())?))
	})
	.method("getPrecipitationFinal", &[], "float", |c| {
		Ok(Return::Float(read_period(c, |period, _| period.precipitation())?))
	})
	.method("getTotalProgress", &[], "float", |c| {
		Ok(Return::Float(read_period(c, |period, age| period.total_progress(age))?))
	})
	.method("getStageProgress", &[], "float", |c| {
		Ok(Return::Float(read_period(c, |period, age| period.stage_progress(age).0 as f32)?))
	})
	.method("getWindAngleDegrees", &[], "float", |c| {
		Ok(Return::Float(read_period(c, |period, _| period.wind_angle_degrees())?))
	})
	.method("getFrontType", &[], "int", |c| {
		Ok(Return::Int(i64::from(read_period(c, |period, _| period.front().sign())?)))
	})
	.method("getMaxTemperatureInfluence", &[], "float", |_| {
		Ok(Return::Float(MAX_TEMPERATURE_INFLUENCE))
	})
	.method("equals", &[ParamType::Object], "boolean", |c| Ok(Return::Bool(is_same_object(c)?)))
}

/// The yes and no questions about the kinds of stage a period has.
fn kinds(b: ClassBuilder) -> ClassBuilder {
	let b = kind_of_period(b, "hasStorm", |kind| kind.is_storm());
	let b = kind_of_period(b, "hasTropical", |kind| kind == StageKind::TropicalStorm);
	let b = kind_of_period(b, "hasBlizzard", |kind| kind == StageKind::Blizzard);
	let b = kind_of_period(b, "hasHeavyRain", |kind| kind == StageKind::HeavyPrecip);
	let b = kind_of_current_stage(b, "isThunderStorm", |kind| kind.is_storm());
	let b = kind_of_current_stage(b, "isTropicalStorm", |kind| kind == StageKind::TropicalStorm);
	kind_of_current_stage(b, "isBlizzard", |kind| kind == StageKind::Blizzard)
}

fn kind_of_period(
	b: ClassBuilder,
	name: &str,
	matches: fn(StageKind) -> bool,
) -> ClassBuilder {
	b.method(name, &[], "boolean", move |c| {
		Ok(Return::Bool(read_period(c, |period, _| period.has_kind(matches))?))
	})
}

fn kind_of_current_stage(
	b: ClassBuilder,
	name: &str,
	matches: fn(StageKind) -> bool,
) -> ClassBuilder {
	b.method(name, &[], "boolean", move |c| {
		Ok(Return::Bool(read_period(c, |period, _| {
			period.current_stage().is_some_and(|stage| matches(stage.kind))
		})?))
	})
}

/// The stages: by place, by world age, the current one and the list.
fn stages(b: ClassBuilder) -> ClassBuilder {
	b.method("getCurrentStageID", &[], "int", |c| {
		let id = read_period(c, |period, _| period.current_stage().map(|stage| stage.kind.id()))?;
		Ok(Return::Int(i64::from(id.unwrap_or(-1))))
	})
	.method("getCurrentStage", &[], "WeatherStage", |c| {
		let place = read_period(c, |period, _| period.current_stage_index())?;
		let source = crate::support::climate_weather::period_source(c)?;
		match place {
			Some(index) => climate_object(c.host, ClimateObject::Stage(source, index as u16)),
			None => Ok(Return::Null),
		}
	})
	.method("getStageForWorldAge", &[DOUBLE], "WeatherStage", |c| {
		let age = c.float(0);
		let place = read_period(c, |period, _| {
			period.stages().iter().position(|stage| stage.start_age <= age && age < stage.end_age())
		})?;
		let source = crate::support::climate_weather::period_source(c)?;
		match place {
			Some(index) => climate_object(c.host, ClimateObject::Stage(source, index as u16)),
			None => Ok(Return::Null),
		}
	})
	.method("getWeatherStages", &[], "ArrayList", |c| {
		let count = read_period(c, |period, _| period.stages().len())?;
		let source = crate::support::climate_weather::period_source(c)?;
		list_of_objects(c, (0..count).map(|index| ClimateObject::Stage(source, index as u16)))
	})
}

/// Stopping the period.
fn controls(b: ClassBuilder) -> ClassBuilder {
	b.method("stopWeatherPeriod", &[], "void", |c| {
		change_climate(c.host, |manager| manager.stop_weather())?;
		nothing()
	})
}

/// The stage ids and the threshold the scripts read from the class table.
fn with_constants(mut def: ClassDef) -> ClassDef {
	let stages = [
		("STAGE_START", 0),
		("STAGE_SHOWERS", 1),
		("STAGE_HEAVY_PRECIP", 2),
		("STAGE_STORM", 3),
		("STAGE_CLEARING", 4),
		("STAGE_MODERATE", 5),
		("STAGE_DRIZZLE", 6),
		("STAGE_BLIZZARD", 7),
		("STAGE_TROPICAL_STORM", 8),
		("STAGE_INTERMEZZO", 9),
		("STAGE_MODDED", 10),
		("STAGE_KATEBOB_STORM", 11),
		("STAGE_MAX", 12),
	];
	def.constants
		.extend(stages.map(|(name, id)| (name.to_owned(), Constant::Number(f64::from(id)))));
	def.constants.push((
		"FRONT_STRENGTH_THRESHOLD".to_owned(),
		Constant::Number(f64::from(FRONT_STRENGTH_THRESHOLD)),
	));
	def
}
