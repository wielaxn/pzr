//! Counts the ticks of a timed save.

use pz_entities::{ResMut, Resources};

use crate::ecs::resources::save_trigger::SaveTrigger;

/// Counts one tick towards the next timed save, and asks for the save when the interval is up.
pub fn raise_autosave(mut trigger: ResMut<SaveTrigger>) {
	trigger.count_tick();
}

/// The system runs only when the trigger saves on a timer.
pub fn saves_on_a_timer(resources: &Resources) -> bool {
	resources.read::<SaveTrigger>().is_some_and(|trigger| trigger.has_interval())
}

/// The systems of a save run only when a save is asked for.
pub fn a_save_is_requested(resources: &Resources) -> bool {
	resources.read::<SaveTrigger>().is_some_and(|trigger| trigger.is_requested())
}
