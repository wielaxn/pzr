//! The climate's events in the flow (spec/sim/live-start.md LS12, LS18, LS21): the manager as the argument of `OnClimateManagerInit`, the first
//! update when the game screen is entered, and `OnClimateTick` once for every game minute the manager worked.

use pz_climate::weather_period::weather_event::{PeriodRef, WeatherEventKind};
use pz_lua::{LuaError, Value};
use pz_lua_classes::support::climate_calls::{ClimateCalls, first_update, make_forecast_at_start};
use pz_lua_classes::support::climate_objects::{
	ClimateObject, manager_value, object_value, season_value,
};

use super::context::FlowContext;
use crate::logic::host::EventError;

const EVENT_CLIMATE_TICK: &str = "OnClimateTick";

fn weather_event_name(kind: WeatherEventKind) -> &'static str {
	match kind {
		WeatherEventKind::PeriodStart => "OnWeatherPeriodStart",
		WeatherEventKind::PeriodStage => "OnWeatherPeriodStage",
		WeatherEventKind::PeriodStop => "OnWeatherPeriodStop",
		WeatherEventKind::PeriodComplete => "OnWeatherPeriodComplete",
	}
}

/// The arguments of an event that gets the climate manager: the manager, or nothing when the host has no sim API.
pub fn manager_arguments(cx: &FlowContext<'_>) -> Result<Vec<Value>, LuaError> {
	match cx.api {
		Some(api) => Ok(vec![manager_value(api.host(), cx.lua)?]),
		None => Ok(Vec::new()),
	}
}

/// The arguments of `OnInitSeasons`: the season object.
pub fn season_arguments(cx: &FlowContext<'_>) -> Result<Vec<Value>, LuaError> {
	match cx.api {
		Some(api) => Ok(vec![season_value(api.host(), cx.lua)?]),
		None => Ok(Vec::new()),
	}
}

/// The forecast of a new world, made while the map loads, right after `OnInitSeasons`: the weather period events of its periods fire here, as the stock's
/// start does, and not at the first update of the game screen.
pub fn forecast_at_start(cx: &FlowContext<'_>) -> Result<Vec<EventError>, LuaError> {
	let Some(api) = cx.api else {
		return Ok(Vec::new());
	};
	if let Err(why) = make_forecast_at_start(api.host()) {
		cx.client.log_line(format!("the forecast was not made: {}", why.0));
	}
	fire_weather_events(cx)
}

/// The first update of the climate, when the game screen is entered (before `OnGameStart`): the channels go live and `OnClimateTick` fires.
pub fn first_climate_update(cx: &FlowContext<'_>) -> Result<Vec<EventError>, LuaError> {
	let Some(api) = cx.api else {
		return Ok(Vec::new());
	};
	if let Err(why) = first_update(api.host()) {
		cx.client.log_line(format!("the climate was not updated: {}", why.0));
	}
	fire_climate_tick(cx)
}

/// Fires the weather period events the manager has waiting, each with the period it is about.
fn fire_weather_events(cx: &FlowContext<'_>) -> Result<Vec<EventError>, LuaError> {
	let Some(api) = cx.api else {
		return Ok(Vec::new());
	};
	let weather = match api.host().world_mut() {
		Ok(mut world) => world.climate_mut().take_weather_events(),
		Err(_) => Vec::new(),
	};
	let mut errors = Vec::new();
	for event in weather {
		let object = match event.period {
			PeriodRef::Real => ClimateObject::Weather,
			PeriodRef::Forecast(offset) => ClimateObject::ForecastPeriod(offset),
		};
		let argument = object_value(api.host(), cx.lua, object)?;
		errors.extend(cx.fire(weather_event_name(event.kind), &[argument])?);
	}
	Ok(errors)
}

/// Fires `OnClimateTick(manager)` once when the manager worked since the last call. The live loop calls this after the climate stage of every
/// update (LS21 step 3).
pub fn fire_climate_tick(cx: &FlowContext<'_>) -> Result<Vec<EventError>, LuaError> {
	let Some(api) = cx.api else {
		return Ok(Vec::new());
	};
	let due = match api.host().world_mut() {
		Ok(mut world) => world.climate_mut().take_minute_tick(),
		Err(_) => false,
	};
	let mut errors = fire_weather_events(cx)?;
	if !due {
		return Ok(errors);
	}
	errors.extend(cx.fire(EVENT_CLIMATE_TICK, &manager_arguments(cx)?)?);
	Ok(errors)
}
