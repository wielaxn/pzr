//! Climate stage, before the manager works: the weather events and the thunder events of the update before, and `OnClimateTick(manager)` for the
//! game minute the manager worked on then (live-start LS18, LS21 step 3: measured, always one update after `EveryOneMinute`; weather spec WP13).

use pz_climate::ClimateManager;
use pz_climate::thunder::thunder_event::ThunderEvent;
use pz_climate::weather_period::weather_event::{WeatherEvent, WeatherEventKind};
use pz_entities::Resources;
use pz_entities::hecs::World;
use pz_lua::Value;

use crate::ecs::lua_thread::{fire_now, with_link};

const EVENT: &str = "OnClimateTick";
const THUNDER_EVENT: &str = "OnThunderEvent";

/// What the manager has for the Lua since the last time.
struct Pending {
	tick: bool,
	weather: Vec<WeatherEvent>,
	thunder: Vec<ThunderEvent>,
	manager: ClimateManager,
}

fn take_pending(resources: &Resources) -> Option<Pending> {
	let mut manager = resources.write::<ClimateManager>()?;
	let tick = manager.take_minute_tick();
	let weather = manager.take_weather_events();
	let thunder = manager.take_thunder_events();
	if !tick && weather.is_empty() && thunder.is_empty() {
		return None;
	}
	Some(Pending {
		tick,
		weather,
		thunder,
		manager: manager.clone(),
	})
}

fn weather_event_name(kind: WeatherEventKind) -> &'static str {
	match kind {
		WeatherEventKind::PeriodStart => "OnWeatherPeriodStart",
		WeatherEventKind::PeriodStage => "OnWeatherPeriodStage",
		WeatherEventKind::PeriodStop => "OnWeatherPeriodStop",
		WeatherEventKind::PeriodComplete => "OnWeatherPeriodComplete",
	}
}

fn thunder_arguments(event: &ThunderEvent) -> [Value; 5] {
	[
		Value::Number(f64::from(event.x)),
		Value::Number(f64::from(event.y)),
		Value::Bool(event.strike),
		Value::Bool(event.lightning),
		Value::Bool(event.rumble),
	]
}

/// What a script set on the climate (a trigger, an admin value, a colour, the generation switch) goes to the simulation's manager before it works.
fn take_script_changes(resources: &Resources) {
	let Some(changed) = with_link(|link| link.take_climate_changes()).flatten() else {
		return;
	};
	if let Some(mut manager) = resources.write::<ClimateManager>() {
		manager.adopt_script_changes(&changed);
	}
}

/// Fires what the manager has for the Lua, after telling the Lua's getters what the manager reads now: the weather period events first (the
/// manager fires them inside its update, before the tick), then thunder, then the tick.
pub fn fire_climate_tick(
	world: &mut World,
	resources: &Resources,
) {
	take_script_changes(resources);
	let Some(pending) = take_pending(resources) else {
		return;
	};
	// pzr:dev D764 the Lua's getters read a copy of the manager made each time something is fired; what a script sets on it reaches the simulation's manager at its next climate stage, not at once
	with_link(|link| link.set_climate(pending.manager));
	for event in &pending.weather {
		let Some(period) = with_link(|link| link.weather_period(event.period)).flatten() else {
			continue;
		};
		fire_now(world, resources, weather_event_name(event.kind), &[period]);
	}
	for event in &pending.thunder {
		fire_now(world, resources, THUNDER_EVENT, &thunder_arguments(event));
	}
	if !pending.tick {
		return;
	}
	let manager_object = with_link(|link| link.climate_manager().cloned()).flatten();
	if let Some(object) = manager_object {
		fire_now(world, resources, EVENT, &[object]);
	}
}
