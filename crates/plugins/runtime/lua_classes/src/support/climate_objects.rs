//! The Lua objects of the climate: what each stands for, the class it is shown as, and the helpers the climate classes share to read the
//! world's manager (spec/sim/live-start.md LS34).

use pz_climate::ClimateManager;
use pz_climate::types::color_slot::ColorSlot;
use pz_climate::types::float_channel_id::FloatChannelId;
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
	/// The season object of the day this many days from the clock's date.
	Season(i32),
	/// The day record of the day this many days from the clock's date.
	Day(i32),
}

impl ClimateObject {
	/// The name of the Lua class an object of this kind is shown as.
	pub fn class_name(self) -> &'static str {
		match self {
			ClimateObject::Manager => "ClimateManager",
			ClimateObject::Moon => "ClimateMoon",
			ClimateObject::Weather => "WeatherPeriod",
			ClimateObject::Float(_) => "ClimateFloat",
			ClimateObject::Snow => "ClimateBool",
			ClimateObject::Color(_) => "ClimateColor",
			ClimateObject::ColorInfo(_) => "ClimateColorInfo",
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
