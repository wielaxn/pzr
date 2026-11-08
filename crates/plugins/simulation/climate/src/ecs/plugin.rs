//! The climate plugin: the clock resource and the Clock stage's two systems.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_stages::{SimStage, WorldAgeHours};
use pz_time::TimePlugin;

use crate::ecs::systems::advance_clock::advance_clock;
use crate::ecs::systems::derive_world_age::derive_world_age;
use crate::logic::clock::WorldClock;

/// Gives an app a [`WorldClock`] (when the host did not insert one) and the world age, and moves them each update. It follows the
/// time plugin, whose pacing system works out the update's multiplier first.
pub struct ClimatePlugin;

impl Plugin for ClimatePlugin {
	fn dependencies(&self) -> Vec<PluginKey> {
		deps![TimePlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		if !ctx.resources.contains::<WorldClock>() {
			ctx.resources.insert(stock_clock());
		}
		if !ctx.resources.contains::<WorldAgeHours>() {
			ctx.resources.insert(WorldAgeHours::default());
		}
		// pzr:dev D036 only the in-game clock and world age exist; seasons, weather and temperature are not modelled yet
		ctx.add_system(SimStage::Clock, advance_clock);
		ctx.add_system(SimStage::Clock, derive_world_age).after(advance_clock);
	}
}

/// The clock of the stock server: 09:00 on the stock start date, a 90 minute day.
fn stock_clock() -> WorldClock {
	let start = crate::logic::clock::ClockStart::default();
	let age = crate::logic::age::world_age_in_hours(0, f64::from(start.hour));
	WorldClock::at_age(age, crate::logic::clock::DEFAULT_DAY_LENGTH_MINUTES)
		.expect("the default day length is positive")
}
