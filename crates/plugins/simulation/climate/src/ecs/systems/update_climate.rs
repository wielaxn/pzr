//! The system that updates the climate manager once a tick.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::climate_manager::ClimateManager;
use crate::logic::clock::WorldClock;

/// Updates the climate (live-start LS21 step 3): the manager works when the game minute has changed. A tick it made waits for the loop,
/// which fires `OnClimateTick` (`ClimateManager::take_minute_tick`).
pub fn update_climate(
	clock: Res<WorldClock>,
	mut manager: ResMut<ClimateManager>,
) {
	manager.update_in_tick(clock.reading());
}
