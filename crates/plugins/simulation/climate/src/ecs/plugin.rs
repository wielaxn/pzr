//! The climate plugin: the clock resource and the Clock stage's two systems.

use pz_entities::{Plugin, PluginCtx, PluginKey, deps};
use pz_stages::{SimStage, WorldAgeHours};
use pz_time::TimePlugin;

use crate::ecs::resources::climate_manager::ClimateManager;
use crate::ecs::systems::advance_clock::advance_clock;
use crate::ecs::systems::derive_world_age::derive_world_age;
use crate::ecs::systems::update_climate::update_climate;
use crate::ecs::systems::update_puddles::update_puddles;
use crate::ecs::systems::update_thunder::update_thunder;
use crate::logic::clock::WorldClock;

/// The seed of the climate manager a plugin makes when the host did not insert one: the stock server's world has no seed of ours to give.
const CLIMATE_SEED: u64 = 0x636c_696d;

/// Gives an app a [`WorldClock`] (when the host did not insert one), the world age and a [`ClimateManager`] (likewise), and moves them each update. It follows the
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
		if !ctx.resources.contains::<ClimateManager>() {
			ctx.resources.insert(ClimateManager::from_seed(CLIMATE_SEED));
		}
		ctx.add_system(SimStage::Clock, advance_clock);
		ctx.add_system(SimStage::Clock, derive_world_age).after(advance_clock);
		ctx.add_system(SimStage::Climate, update_climate);
		ctx.add_system(SimStage::Climate, update_puddles).after(update_climate);
		ctx.add_system(SimStage::Climate, update_thunder).after(update_climate);
	}
}

/// The clock of the stock server: 09:00 on the stock start date, a 90 minute day.
fn stock_clock() -> WorldClock {
	let start = crate::logic::clock::ClockStart::default();
	let age = crate::logic::age::world_age_in_hours(0, f64::from(start.hour));
	WorldClock::at_age(age, crate::logic::clock::DEFAULT_DAY_LENGTH_MINUTES)
		.expect("the default day length is positive")
}
