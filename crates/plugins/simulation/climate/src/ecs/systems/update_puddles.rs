//! The system that updates the wet ground and the puddles once per update of the game world.

use pz_entities::{Res, ResMut};
use pz_time::UpdatePacing;

use crate::ecs::resources::climate_manager::ClimateManager;

/// Moves the puddle values by one update (spec weather WP20), with the update's thirty-frame multiplier.
pub fn update_puddles(
	pacing: Res<UpdatePacing>,
	mut manager: ResMut<ClimateManager>,
) {
	manager.update_puddles(pacing.thirty_fps() as f32);
}
