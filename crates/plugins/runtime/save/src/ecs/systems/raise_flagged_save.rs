//! Turns a raised flag (a signal, another thread) into a request to save.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::save_flag::SaveFlag;
use crate::ecs::resources::save_trigger::SaveTrigger;

/// Asks for a save when the flag is raised.
pub fn raise_flagged_save(
	flag: Res<SaveFlag>,
	mut trigger: ResMut<SaveTrigger>,
) {
	if flag.take() {
		trigger.request();
	}
}
