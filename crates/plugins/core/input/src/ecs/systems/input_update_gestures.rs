//! Input stage: the taps, double taps and holds found this frame are written to their actions.

use pz_entities::hecs::Entity;
use pz_entities::{Res, ResMut};

use crate::ecs::resources::action_state::ResourceActionState;
use crate::ecs::resources::tracking_state::ResourceInputTrackingState;
use crate::logic::action_state::{action_state_ensure_entry, offset_microseconds};
use crate::types::action::ActionDevice;
use crate::types::action_data::ActionData;

pub fn input_update_gestures(
	mut action_state: ResMut<ResourceActionState>,
	tracking_state: Res<ResourceInputTrackingState>,
) {
	let now = tracking_state.current_now_ms;
	let tick_start = tracking_state.current_tick_start_ms;
	let mut write = |found: &std::collections::BTreeMap<ActionDevice, Option<Entity>>,
	                 apply: fn(&mut ActionData)| {
		for (action_device, window) in found {
			let data = action_state_ensure_entry(
				&mut action_state,
				action_device.action,
				action_device.device_id,
			);
			apply(data);
			data.timestamp = now;
			if window.is_some() {
				data.window = *window;
			}
			if tick_start > 0.0 {
				data.subtick_offsets.push(offset_microseconds(now, tick_start));
			}
		}
	};
	write(&tracking_state.hold_starts_this_tick, |data| {
		data.is_holding = true;
		data.just_started_holding = true;
		data.unconsumed_hold_starts += 1;
	});
	write(&tracking_state.hold_stops_this_tick, |data| {
		data.is_holding = false;
		data.just_stopped_holding = true;
		data.unconsumed_hold_stops += 1;
	});
	write(&tracking_state.taps_this_tick, |data| {
		data.just_tapped = true;
		data.unconsumed_taps += 1;
	});
	write(&tracking_state.double_taps_this_tick, |data| {
		data.just_double_tapped = true;
		data.unconsumed_double_taps += 1;
	});
}
