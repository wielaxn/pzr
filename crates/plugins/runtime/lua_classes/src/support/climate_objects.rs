//! The Lua objects of the climate: what each stands for, the class it is shown as, and the helpers the climate classes share to read the
//! world's manager (spec/sim/live-start.md LS34).

use pz_climate::ClimateManager;
use pz_climate::types::color_slot::ColorSlot;
use pz_climate::types::float_channel_id::FloatChannelId;
use pz_climate::weather_period::weather_event::PeriodRef;
use pz_lua::{Exception, Lua, LuaError, Return, Value};

use super::builder::Ctx;
use super::climate_calls::ClimateCalls;
use super::host::Host;
use super::target::Target;

/// A part of the climate a Lua object stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClimateObject {
	/// `getClimateManager()`.
	Manager,
	/// `getClimateMoon()`.
	Moon,
	/// `getWeatherPeriod()`.
	Weather,
	Float(FloatChannelId),
	/// The snow channel.
	Snow,
	/// The colour channel: 0 the global light, 1 the new fog.
	Color(u8),
	/// A fixed colour of the manager or the weather period.
	ColorInfo(ColorSlot),
	/// The final colour of a colour channel (0 the global light, 1 the new fog), as `getGlobalLight()` hands it out.
	ChannelColour(u8),
	/// The season object of the day this many days from the clock's date.
	Season(i32),
	/// The day record of the day this many days from the clock's date.
	Day(i32),
	/// The dummy weather period of the forecast day this many days from today.
	ForecastPeriod(i32),
	/// A stage of a weather period: the period and the stage's place in its list.
	Stage(PeriodRef, u16),
	/// `getClimateForecaster()`.
	Forecaster,
	/// The forecast of the day this many days from today.
	Forecast(i32),
	/// One quantity of a day forecast: the day and the quantity (`ForecastQuantity` as a number).
	ForecastValue(i32, u8),
	/// `getThunderStorm()`.
	Thunder,
	/// A thunder cloud by its place in the storm's list.
	ThunderCloud(u16),
	/// `IsoPuddles.getInstance()`.
	Puddles,
	/// One of the puddle values by its number.
	PuddleFloat(u8),
}

impl ClimateObject {
	/// The name of the Lua class an object of this kind is shown as.
	pub fn class_name(self) -> &'static str {
		match self {
			ClimateObject::Manager => "ClimateManager",
			ClimateObject::Moon => "ClimateMoon",
			ClimateObject::Weather | ClimateObject::ForecastPeriod(_) => "WeatherPeriod",
			ClimateObject::Stage(..) => "WeatherStage",
			ClimateObject::Forecaster => "ClimateForecaster",
			ClimateObject::Forecast(_) => "DayForecast",
			ClimateObject::ForecastValue(..) => "ForecastValue",
			ClimateObject::Thunder => "ThunderStorm",
			ClimateObject::ThunderCloud(_) => "ThunderCloud",
			ClimateObject::Puddles => "IsoPuddles",
			ClimateObject::PuddleFloat(_) => "PuddlesFloat",
			ClimateObject::Float(_) => "ClimateFloat",
			ClimateObject::Snow => "ClimateBool",
			ClimateObject::Color(_) => "ClimateColor",
			ClimateObject::ColorInfo(_) | ClimateObject::ChannelColour(_) => "ClimateColorInfo",
			ClimateObject::Season(_) => "ErosionSeason",
			ClimateObject::Day(_) => "DayInfo",
		}
	}
}

/// A climate object as the value a method returns.
pub fn climate_object(
	host: &Host,
	object: ClimateObject,
) -> Result<Return, Exception> {
	let world = host.world()?;
	Ok(host.object(&world, Target::Climate(object)))
}

/// The climate object the method was called on.
pub fn this_object(c: &Ctx<'_, '_>) -> Result<ClimateObject, Exception> {
	match c.this()? {
		Target::Climate(object) => Ok(object),
		_ => Err(Exception("the object is not part of the climate".to_owned())),
	}
}

/// Reads the world's climate manager.
pub fn with_climate<R>(
	host: &Host,
	read: impl FnOnce(&ClimateManager) -> R,
) -> Result<R, Exception> {
	let world = host.world()?;
	let manager = world.climate();
	Ok(read(&manager))
}

/// Changes the world's climate manager.
pub fn change_climate<R>(
	host: &Host,
	change: impl FnOnce(&mut ClimateManager) -> R,
) -> Result<R, Exception> {
	let mut world = host.world_mut()?;
	let mut manager = world.climate_mut();
	host.note_climate_changed();
	Ok(change(&mut manager))
}

/// A climate object as a Lua value, for the arguments of an event.
pub fn object_value(
	host: &Host,
	lua: &Lua,
	object: ClimateObject,
) -> Result<Value, LuaError> {
	lua.make_object(host.bits_of(Target::Climate(object)), object.class_name())
}

/// The climate manager as a Lua value: the argument of `OnClimateManagerInit` and `OnClimateTick`.
pub fn manager_value(
	host: &Host,
	lua: &Lua,
) -> Result<Value, LuaError> {
	object_value(host, lua, ClimateObject::Manager)
}

/// The season object of today as a Lua value: the argument of `OnInitSeasons`.
pub fn season_value(
	host: &Host,
	lua: &Lua,
) -> Result<Value, LuaError> {
	object_value(host, lua, ClimateObject::Season(0))
}
