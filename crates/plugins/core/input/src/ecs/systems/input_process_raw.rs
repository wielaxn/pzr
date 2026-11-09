//! Input stage: the raw events of the frame are folded into the newest state of each input, and taps, holds and double taps are timed.

use pz_entities::{Res, ResMut};

use crate::ecs::resources::input_map::ResourceInputMap;
use crate::ecs::resources::raw_input::ResourceRawInput;
use crate::ecs::resources::timing_config::ResourceInputTimingConfig;
use crate::ecs::resources::tracking_state::ResourceInputTrackingState;
use crate::logic::input_map::{input_map_get_double_tap_details, input_map_get_tap_details};
use crate::types::action::ActionDevice;
use crate::types::raw_event::RawInputEvent;
use crate::types::tracker::PhysicalInputTrackerKey;

pub fn input_process_raw(
	mut raw_input: ResMut<ResourceRawInput>,
	mut tracking_state: ResMut<ResourceInputTrackingState>,
	timing_config: Res<ResourceInputTimingConfig>,
	input_map: Res<ResourceInputMap>,
) {
	for event in raw_input.events.clone() {
		remember_first_press(&mut tracking_state, &event);
		remember_latest_state(&mut tracking_state, &event);
		record_physical_state(&mut raw_input, &mut tracking_state, &event);
		if !event.physical_input.is_relative() {
			process_timing(&timing_config, &input_map, &mut tracking_state, &event);
		}
	}
}

fn tracker_key_of(event: &RawInputEvent) -> PhysicalInputTrackerKey {
	PhysicalInputTrackerKey {
		physical_input: event.physical_input,
		device_id: event.device_id,
	}
}

/// Keeps the first press of each button in the frame, whatever becomes of it later in the frame.
fn remember_first_press(
	tracking_state: &mut ResourceInputTrackingState,
	event: &RawInputEvent,
) {
	if event.pressed && !event.physical_input.is_relative() {
		tracking_state.presses_this_frame.entry(tracker_key_of(event)).or_insert(*event);
	}
}

/// Keeps the newest event of each input; relative inputs (motion, wheel) add up instead.
fn remember_latest_state(
	tracking_state: &mut ResourceInputTrackingState,
	event: &RawInputEvent,
) {
	let Some(latest) = tracking_state.latest_physical_states.get_mut(&tracker_key_of(event)) else {
		tracking_state.latest_physical_states.insert(tracker_key_of(event), *event);
		return;
	};
	if event.physical_input.is_relative() {
		latest.value += event.value;
		latest.timestamp = latest.timestamp.max(event.timestamp);
		latest.window = event.window;
	} else if event.timestamp >= latest.timestamp {
		*latest = *event;
	}
}

fn record_physical_state(
	raw_input: &mut ResourceRawInput,
	tracking_state: &mut ResourceInputTrackingState,
	event: &RawInputEvent,
) {
	raw_input.active_physical_keys.insert(event.physical_input, event.pressed);
	if !event.pressed {
		tracking_state.suppressed_keys.remove(&tracker_key_of(event));
	}
}

fn process_timing(
	default_timing: &ResourceInputTimingConfig,
	input_map: &ResourceInputMap,
	tracking_state: &mut ResourceInputTrackingState,
	event: &RawInputEvent,
) {
	let tracker_key = tracker_key_of(event);
	let tap_mapping = input_map_get_tap_details(input_map, event.physical_input);
	let hold_mapping =
		crate::logic::input_map::input_map_get_hold_details(input_map, event.physical_input);
	let double_tap_mapping = input_map_get_double_tap_details(input_map, event.physical_input);
	let max_tap_duration = tap_mapping
		.filter(|mapping| mapping.timing_override.has_override)
		.map_or(default_timing.max_tap_duration_ms, |mapping| {
			mapping.timing_override.max_tap_duration_ms
		});
	let max_double_tap_interval = double_tap_mapping
		.filter(|mapping| mapping.timing_override.has_override)
		.map_or(default_timing.max_double_tap_interval_ms, |mapping| {
			mapping.timing_override.max_double_tap_interval_ms
		});
	let action_device = |action| ActionDevice {
		action,
		device_id: event.device_id,
	};
	let mut state =
		tracking_state.physical_input_tracker.get(&tracker_key).copied().unwrap_or_default();

	if !state.currently_pressed && event.pressed {
		state.press_start_time = event.timestamp;
		state.currently_pressed = true;
		state.hold_triggered = false;
		state.window = event.window;
		let second_tap = state.tap_detected_time > 0.0
			&& event.timestamp - state.tap_detected_time <= f64::from(max_double_tap_interval);
		if second_tap {
			if let Some(mapping) = double_tap_mapping {
				tracking_state
					.double_taps_this_tick
					.insert(action_device(mapping.action), event.window);
			}
			state.tap_detected_time = 0.0;
		}
	} else if state.currently_pressed && !event.pressed {
		let press_duration_ms = event.timestamp - state.press_start_time;
		state.last_release_time = event.timestamp;
		state.currently_pressed = false;
		state.window = event.window;
		if !state.hold_triggered && press_duration_ms <= f64::from(max_tap_duration) {
			if !tracking_state.suppressed_keys.contains(&tracker_key) {
				if let Some(mapping) = tap_mapping {
					tracking_state
						.taps_this_tick
						.insert(action_device(mapping.action), event.window);
				}
				state.tap_detected_time = if double_tap_mapping.is_some() {
					event.timestamp
				} else {
					0.0
				};
			}
		} else {
			state.tap_detected_time = 0.0;
		}
		if state.hold_triggered {
			if let Some(mapping) = hold_mapping {
				tracking_state
					.hold_stops_this_tick
					.insert(action_device(mapping.action), event.window);
			}
			state.hold_triggered = false;
		}
	}
	tracking_state.physical_input_tracker.insert(tracker_key, state);
}
