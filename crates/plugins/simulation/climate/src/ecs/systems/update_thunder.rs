//! The system that moves the thunder clouds once per update of the game world.

use pz_entities::{Res, ResMut};
use pz_time::UpdatePacing;

use crate::ecs::resources::climate_manager::ClimateManager;
use crate::logic::clock::WorldClock;

/// The thirty-frame multiplier of one second of game time at game speed 1: an update of the multiplier `m` lasts `m / 30` seconds.
const REFERENCE_UPDATES_PER_SECOND: f32 = 30.0;

/// Moves the thunder clouds by one update (spec weather WP21), counting game seconds at the speed the game runs.
pub fn update_thunder(
	clock: Res<WorldClock>,
	pacing: Res<UpdatePacing>,
	mut manager: ResMut<ClimateManager>,
) {
	manager.update_thunder(
		clock.age_hours(),
		pacing.thirty_fps() as f32 / REFERENCE_UPDATES_PER_SECOND,
	);
}
