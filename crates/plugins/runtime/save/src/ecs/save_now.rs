//! Saving at once, for a program that is about to stop.

use pz_entities::Runner;

use crate::ecs::resources::save_trigger::SaveTrigger;

/// Asks for a save and runs the tick that makes it. Does nothing in an app without the save plugin.
pub fn save_now(runner: &mut Runner) {
	let Some(mut trigger) = runner.resources.write::<SaveTrigger>() else {
		return;
	};
	trigger.request();
	drop(trigger);
	runner.tick();
}
