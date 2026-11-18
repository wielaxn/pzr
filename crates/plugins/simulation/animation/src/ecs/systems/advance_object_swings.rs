//! Animation stage: every swinging door or gate moves on by one update of the game's clock (spec render/object-animations OA3).

use pz_entities::Res;
use pz_time::UpdatePacing;
use pz_world::SharedObjectSwings;

/// The doors that swing play their clip on by the update's raw multiplier; a swing that reaches its end is gone, and with it its `isAnimating`.
/// A paused game runs no update, so no swing moves while it is paused.
pub fn advance_object_swings(
	pacing: Res<UpdatePacing>,
	swings: Res<SharedObjectSwings>,
) {
	swings.lock().advance(pacing.raw() as f32);
}

/// The system runs only while a door swings.
pub fn a_door_swings(resources: &pz_entities::Resources) -> bool {
	resources.read::<SharedObjectSwings>().is_some_and(|swings| swings.lock().any())
}
