//! Input stage: a relative mouse input that had no event this frame goes back to zero.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::action_state::ResourceActionState;
use crate::ecs::resources::input_map::ResourceInputMap;
use crate::ecs::resources::tracking_state::ResourceInputTrackingState;
use crate::logic::action_state::{ActionChange, action_state_update};
use crate::types::device::DEVICE_ID_MOUSE;
use crate::types::tracker::PhysicalInputTrackerKey;

pub fn input_reset_relative(
	input_map: Res<ResourceInputMap>,
	mut action_state: ResMut<ResourceActionState>,
	tracking_state: Res<ResourceInputTrackingState>,
) {
	for (physical_input, action) in &input_map.axis_action_map {
		if !physical_input.is_relative() {
			continue;
		}
		let key = PhysicalInputTrackerKey {
			physical_input: *physical_input,
			device_id: DEVICE_ID_MOUSE,
		};
		if tracking_state.latest_physical_states.contains_key(&key) {
			continue;
		}
		action_state_update(
			&mut action_state,
			*action,
			DEVICE_ID_MOUSE,
			ActionChange {
				pressed: false,
				value: 0.0,
				timestamp: tracking_state.current_now_ms,
				tick_start_timestamp: tracking_state.current_tick_start_ms,
				window: None,
			},
		);
	}
}
