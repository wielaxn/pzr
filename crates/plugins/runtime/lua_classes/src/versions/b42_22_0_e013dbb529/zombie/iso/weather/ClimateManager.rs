//! The Lua class `zombie.iso.weather.ClimateManager`: the world's climate (spec/sim/calendar-climate.md "Control and reading" and Part 2,
//! spec/sim/live-start.md LS18, LS34). Every channel reads 0 until the manager's first update.

use std::rc::Rc;

use pz_climate::types::color_slot::ColorSlot;
use pz_climate::types::float_channel_id::{FLOAT_CHANNEL_COUNT, FloatChannelId};
use pz_climate::types::rgba::Rgba;
use pz_climate::types::season_colour_key::{DayPart, SeasonColourKey};
use pz_climate::weather_period::stage_kind::StageKind;
use pz_lua::{ClassDef, Constant, Return};

use crate::support::builder::ClassBuilder;
use crate::support::climate_calls::update_from_clock;
use crate::support::climate_objects::{
	ClimateObject, change_climate, climate_object, with_climate,
};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, FLOAT, INT, nothing};

pub const LONG_NAME: &str = "zombie.iso.weather.ClimateManager";
const CLASS_NAME: &str = "ClimateManager";
/// How many boolean and colour channels there are.
const BOOL_CHANNEL_COUNT: usize = 1;
const COLOR_CHANNEL_COUNT: usize = 2;

pub fn build(host: &Rc<Host>) -> ClassDef {
	let b = ClassBuilder::new(host, CLASS_NAME, LONG_NAME);
	let b = channel_getters(b);
	let b = derived_getters(b);
	let b = season_and_day_objects(b);
	let b = colour_objects(b);
	let b = channel_objects(b);
	let b = controls(b);
	let b = weather_calls(b);
	with_constants(b.build())
}

/// A getter that answers the final value of one channel.
fn channel_getter(
	b: ClassBuilder,
	name: &str,
	id: FloatChannelId,
) -> ClassBuilder {
	b.method(name, &[], "float", move |c| {
		Ok(Return::Float(with_climate(c.host, |manager| manager.value(id))?))
	})
}

fn channel_getters(b: ClassBuilder) -> ClassBuilder {
	let b = channel_getter(b, "getTemperature", FloatChannelId::Temperature);
	let b = channel_getter(b, "getHumidity", FloatChannelId::Humidity);
	let b = channel_getter(b, "getWindIntensity", FloatChannelId::WindIntensity);
	let b = channel_getter(b, "getWindAngleIntensity", FloatChannelId::WindAngleIntensity);
	let b = channel_getter(b, "getCloudIntensity", FloatChannelId::CloudIntensity);
	let b = channel_getter(b, "getFogIntensity", FloatChannelId::FogIntensity);
	let b = channel_getter(b, "getNightStrength", FloatChannelId::NightStrength);
	let b = channel_getter(b, "getDayLightStrength", FloatChannelId::DaylightStrength);
	let b = channel_getter(b, "getGlobalLightIntensity", FloatChannelId::GlobalLightIntensity);
	let b = channel_getter(b, "getAmbient", FloatChannelId::Ambient);
	let b = channel_getter(b, "getDesaturation", FloatChannelId::Desaturation);
	let b = channel_getter(b, "getViewDistance", FloatChannelId::ViewDistance);
	let b = channel_getter(b, "getRainIntensity", FloatChannelId::PrecipitationIntensity);
	channel_getter(b, "getPrecipitationIntensity", FloatChannelId::PrecipitationIntensity)
}

/// The values the manager keeps besides its channels, and the weather's yes and no questions.
fn derived_getters(b: ClassBuilder) -> ClassBuilder {
	b.method("getBaseTemperature", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.base_temperature())?))
	})
	.method("getAirMass", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.air_mass())?))
	})
	.method("getAirMassTemperature", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.air_mass_temperature())?))
	})
	.method("getWindAngleDegrees", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.wind_angle_degrees())?))
	})
	.method("getWindspeedKph", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.windspeed_kph())?))
	})
	.method("isRaining", &[], "boolean", |c| {
		Ok(Return::Bool(with_climate(c.host, |m| m.is_raining())?))
	})
	.method("isSnowing", &[], "boolean", |c| {
		Ok(Return::Bool(with_climate(c.host, |m| m.is_snowing())?))
	})
	.method("getSnowIntensity", &[], "float", |c| {
		let snowing = with_climate(c.host, |m| {
			m.is_snowing().then(|| m.value(FloatChannelId::PrecipitationIntensity))
		})?;
		Ok(Return::Float(snowing.unwrap_or(0.0)))
	})
	.method("getSnowStrength", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.snow_ground().strength())?))
	})
	.method("getSnowFracNow", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.snow_ground().fraction())?))
	})
	.method("getPrecipitationIsSnow", &[], "boolean", |c| {
		Ok(Return::Bool(with_climate(c.host, |m| m.snow().final_value())?))
	})
	.method("isUpdated", &[], "boolean", |c| {
		Ok(Return::Bool(with_climate(c.host, |m| m.is_updated())?))
	})
	.method("getSimplexOffsetA", &[], "float", |c| offset(c, |o| o.a))
	.method("getSimplexOffsetB", &[], "float", |c| offset(c, |o| o.b))
	.method("getSimplexOffsetC", &[], "float", |c| offset(c, |o| o.c))
	.method("getSimplexOffsetD", &[], "float", |c| offset(c, |o| o.d))
}

/// The weather's own calls: the front, the thunder, the wind and the season the manager reads, and starting and stopping weather by hand.
// pzr:dev D761 not built: the modded period builder, `startThunderCloud`, `triggerKateBobIntroStorm`, the `transmit*` calls, `getWindForceMovement` and `getClimateHistory`
fn weather_calls(b: ClassBuilder) -> ClassBuilder {
	let b = weather_objects(b);
	let b = weather_readings(b);
	weather_triggers(b)
}

fn weather_objects(b: ClassBuilder) -> ClassBuilder {
	b.method("getGlobalLight", &[], "ClimateColorInfo", |c| {
		climate_object(c.host, ClimateObject::ChannelColour(0))
	})
	.method("getNewFog", &[], "ClimateColorInfo", |c| {
		climate_object(c.host, ClimateObject::ChannelColour(1))
	})
	.method("getThunderStorm", &[], "ThunderStorm", |c| {
		climate_object(c.host, ClimateObject::Thunder)
	})
	.method("getClimateForecaster", &[], "ClimateForecaster", |c| {
		climate_object(c.host, ClimateObject::Forecaster)
	})
}

fn weather_readings(b: ClassBuilder) -> ClassBuilder {
	b.method("getFrontStrength", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.weather().front_strength())?))
	})
	.method("getIsThunderStorming", &[], "boolean", |c| {
		Ok(Return::Bool(with_climate(c.host, |m| m.thunder().has_active_clouds())?))
	})
	.method("getWeatherInterference", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.weather_interference())?))
	})
	.method("getSeasonId", &[], "int", |c| {
		let date = c.host.world()?.clock().date();
		Ok(Return::Int(i64::from(with_climate(c.host, |m| m.manager_season(date).0)?)))
	})
	.method("getSeasonProgression", &[], "float", |c| {
		let date = c.host.world()?.clock().date();
		Ok(Return::Float(with_climate(c.host, |m| m.manager_season(date).1)?))
	})
	.method("getWindPower", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.value(FloatChannelId::WindIntensity))?))
	})
	.method("getWindAngleRadians", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.wind_angle_degrees().to_radians())?))
	})
	.method("getWindSpeedMovement", &[], "float", |c| {
		Ok(Return::Float(with_climate(c.host, |m| m.wind_speed_movement())?))
	})
	.method("getEnabledWeatherGeneration", &[], "boolean", |c| {
		Ok(Return::Bool(with_climate(c.host, |m| m.is_weather_generation_enabled())?))
	})
	.method("setEnabledWeatherGeneration", &[BOOLEAN], "void", |c| {
		let enabled = c.bool(0);
		change_climate(c.host, |m| m.set_weather_generation_enabled(enabled))?;
		nothing()
	})
}

/// `triggerCustomWeather` and its like: the clock's reading is the moment the period starts.
fn weather_triggers(b: ClassBuilder) -> ClassBuilder {
	b.method("triggerCustomWeather", &[FLOAT, BOOLEAN], "boolean", |c| {
		let (strength, warm) = (c.float32(0), c.bool(1));
		let reading = c.host.world()?.clock().reading();
		Ok(Return::Bool(change_climate(c.host, |m| {
			m.trigger_custom_weather(&reading, strength, warm)
		})?))
	})
	.method("triggerCustomWeatherStage", &[INT, FLOAT], "boolean", |c| {
		let Some(stage) = StageKind::from_id(c.int32(0)) else {
			return Ok(Return::Bool(false));
		};
		let hours = c.float32(1);
		let reading = c.host.world()?.clock().reading();
		Ok(Return::Bool(change_climate(c.host, |m| {
			m.trigger_custom_weather_stage(&reading, stage, hours)
		})?))
	})
	.method("triggerWinterIsComingStorm", &[], "boolean", |c| {
		let reading = c.host.world()?.clock().reading();
		Ok(Return::Bool(change_climate(c.host, |m| m.trigger_winter_is_coming_storm(&reading))?))
	})
	.method("stopWeatherAndThunder", &[], "void", |c| {
		change_climate(c.host, |m| m.stop_weather())?;
		nothing()
	})
}

fn offset(
	c: &crate::support::builder::Ctx<'_, '_>,
	pick: fn(pz_climate::logic::noise_offsets::NoiseOffsets) -> f64,
) -> Result<Return, pz_lua::Exception> {
	Ok(Return::Float(with_climate(c.host, |m| pick(m.offsets()) as f32)?))
}

/// The season, the days around today and the weather period.
fn season_and_day_objects(b: ClassBuilder) -> ClassBuilder {
	b.method("getSeason", &[], "ErosionSeason", |c| {
		climate_object(c.host, ClimateObject::Season(0))
	})
	.method("getCurrentDay", &[], "DayInfo", |c| climate_object(c.host, ClimateObject::Day(0)))
	.method("getNextDay", &[], "DayInfo", |c| climate_object(c.host, ClimateObject::Day(1)))
	.method("getPreviousDay", &[], "DayInfo", |c| climate_object(c.host, ClimateObject::Day(-1)))
	.method("getWeatherPeriod", &[], "WeatherPeriod", |c| {
		climate_object(c.host, ClimateObject::Weather)
	})
	.method("getDayMeanTemperature", &[], "float", |c| {
		let date = c.host.world()?.clock().date();
		Ok(Return::Float(with_climate(c.host, |m| m.season_day(date, 0).mean_temperature as f32)?))
	})
	.static_fn("getInstance", &[], CLASS_NAME, |c| climate_object(c.host, ClimateObject::Manager))
}

/// A getter that answers one of the manager's fixed colours.
fn colour_getter(
	b: ClassBuilder,
	name: &str,
	slot: ColorSlot,
) -> ClassBuilder {
	b.method(name, &[], "ClimateColorInfo", move |c| {
		climate_object(c.host, ClimateObject::ColorInfo(slot))
	})
}

fn colour_objects(b: ClassBuilder) -> ClassBuilder {
	let b = colour_getter(b, "getColNightNoMoon", ColorSlot::NightNoMoon);
	let b = colour_getter(b, "getColNightMoon", ColorSlot::NightMoon);
	let b = colour_getter(b, "getColFog", ColorSlot::Fog);
	let b = colour_getter(b, "getColFogLegacy", ColorSlot::FogLegacy);
	let b = colour_getter(b, "getColFogNew", ColorSlot::FogNew);
	let b = colour_getter(b, "getFogTintStorm", ColorSlot::FogTintStorm);
	let b = colour_getter(b, "getFogTintTropical", ColorSlot::FogTintTropical);
	let b = season_colour_setter(b, "setSeasonColorDawn", DayPart::Dawn);
	let b = season_colour_setter(b, "setSeasonColorDay", DayPart::Day);
	season_colour_setter(b, "setSeasonColorDusk", DayPart::Dusk)
}

/// `setSeasonColorDawn(sky, season, red, green, blue, alpha, exterior)` and its two like: the scripts' table of seasonal light colours.
fn season_colour_setter(
	b: ClassBuilder,
	name: &str,
	part: DayPart,
) -> ClassBuilder {
	b.method(name, &[INT, INT, FLOAT, FLOAT, FLOAT, FLOAT, BOOLEAN], "void", move |c| {
		let key = SeasonColourKey {
			part,
			sky: c.int32(0),
			season: c.int32(1),
			exterior: c.bool(6),
		};
		let colour = Rgba::new(c.float32(2), c.float32(3), c.float32(4), c.float32(5));
		change_climate(c.host, |manager| manager.set_season_colour(key, colour))?;
		nothing()
	})
}

/// The channel objects by number.
fn channel_objects(b: ClassBuilder) -> ClassBuilder {
	b.method("getClimateFloat", &[INT], "ClimateFloat", |c| {
		match usize::try_from(c.int(0)).ok().and_then(FloatChannelId::from_index) {
			Some(id) => climate_object(c.host, ClimateObject::Float(id)),
			None => Ok(Return::Null),
		}
	})
	.method("getClimateBool", &[INT], "ClimateBool", |c| match c.int(0) {
		0 => climate_object(c.host, ClimateObject::Snow),
		_ => Ok(Return::Null),
	})
	.method("getClimateColor", &[INT], "ClimateColor", |c| match c.int(0) {
		kind @ 0..=1 => climate_object(c.host, ClimateObject::Color(kind as u8)),
		_ => Ok(Return::Null),
	})
	.method("getFloatMax", &[], "int", |_| Ok(Return::Int(FLOAT_CHANNEL_COUNT as i64)))
	.method("getBoolMax", &[], "int", |_| Ok(Return::Int(BOOL_CHANNEL_COUNT as i64)))
	.method("getColorMax", &[], "int", |_| Ok(Return::Int(COLOR_CHANNEL_COUNT as i64)))
}

/// `update()` and the resets of the admin and override controls.
fn controls(b: ClassBuilder) -> ClassBuilder {
	b.method("update", &[], "void", |c| {
		update_from_clock(c.host)?;
		nothing()
	})
	.method("resetOverrides", &[], "void", |c| {
		change_climate(c.host, |manager| manager.reset_controls())?;
		nothing()
	})
	.method("resetAdmin", &[], "void", |c| {
		change_climate(c.host, |manager| manager.reset_controls())?;
		nothing()
	})
}

/// The channel numbers and counts the scripts read from the class table.
fn with_constants(mut def: ClassDef) -> ClassDef {
	for id in FloatChannelId::ALL {
		def.constants.push((id.constant_name().to_owned(), Constant::Number(id.index() as f64)));
	}
	let numbers = [
		("FLOAT_MAX", FLOAT_CHANNEL_COUNT),
		("BOOL_IS_SNOW", 0),
		("BOOL_MAX", BOOL_CHANNEL_COUNT),
		("COLOR_GLOBAL_LIGHT", 0),
		("COLOR_NEW_FOG", 1),
		("COLOR_MAX", COLOR_CHANNEL_COUNT),
	];
	def.constants
		.extend(numbers.map(|(name, value)| (name.to_owned(), Constant::Number(value as f64))));
	def
}
