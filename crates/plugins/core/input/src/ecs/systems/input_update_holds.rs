//! Input stage: a press that has lasted long enough becomes a hold.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::input_map::ResourceInputMap;
use crate::ecs::resources::timing_config::ResourceInputTimingConfig;
use crate::ecs::resources::tracking_state::ResourceInputTrackingState;
use crate::logic::input_map::input_map_get_hold_details;
use crate::types::action::ActionDevice;

pub fn input_update_ongoing_holds(
	input_map: Res<ResourceInputMap>,
	mut tracking_state: ResMut<ResourceInputTrackingState>,
	default_timing: Res<ResourceInputTimingConfig>,
) {
	let now = tracking_state.current_now_ms;
	let waiting: Vec<_> = tracking_state
		.physical_input_tracker
		.iter()
		.filter(|(key, state)| {
			state.currently_pressed
				&& !state.hold_triggered
				&& !tracking_state.consumed_inputs.contains(key)
				&& !tracking_state.suppressed_keys.contains(key)
		})
		.map(|(key, state)| (*key, *state))
		.collect();
	for (tracker_key, state) in waiting {
		let Some(mapping) = input_map_get_hold_details(&input_map, tracker_key.physical_input)
		else {
			continue;
		};
		let min_hold_duration = if mapping.timing_override.has_override {
			mapping.timing_override.min_hold_duration_ms
		} else {
			default_timing.min_hold_duration_ms
		};
		if now - state.press_start_time >= f64::from(min_hold_duration) {
			tracking_state.hold_starts_this_tick.insert(
				ActionDevice {
					action: mapping.action,
					device_id: tracker_key.device_id,
				},
				state.window,
			);
			if let Some(own) = tracking_state.physical_input_tracker.get_mut(&tracker_key) {
				own.hold_triggered = true;
			}
		}
	}
}
