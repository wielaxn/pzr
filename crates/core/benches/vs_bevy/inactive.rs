//! Systems that never run, for bevy: a run condition that is false. The counterpart of the inactive plugins of `scheduler/planning.rs`.

use bevy_ecs::prelude::IntoScheduleConfigs;

use crate::generated_schedule::GeneratedApp;
use crate::planning::{INACTIVE_PLUGINS, INACTIVE_SYSTEMS_PER_PLUGIN};

/// Adds the systems of the inactive plugins to the first stage's schedule.
pub fn add_inactive_systems(generated: &mut GeneratedApp) {
	for _ in 0..INACTIVE_PLUGINS * INACTIVE_SYSTEMS_PER_PLUGIN {
		generated.app.schedules[0].add_systems((|| {}).run_if(|| false));
	}
}
