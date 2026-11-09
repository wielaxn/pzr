//! Input stage: buttons, axes and axis pairs become the state of their actions.

use std::collections::BTreeSet;

use pz_entities::hecs::Entity;
use pz_entities::{Res, ResMut};

use crate::ecs::resources::action_state::ResourceActionState;
use crate::ecs::resources::input_map::ResourceInputMap;
use crate::ecs::resources::raw_input::ResourceRawInput;
use crate::ecs::resources::tracking_state::ResourceInputTrackingState;
use crate::logic::action_state::{
	ActionChange, action_state_update, action_state_update_axis_pair,
};
use crate::logic::input_map::{input_map_get_axis_action, input_map_get_button_action};
use crate::types::action::Action;
use crate::types::device::DeviceId;
use crate::types::mapping::AxisPairBinding;
use crate::types::physical_key::PhysicalKey;
use crate::types::raw_event::RawInputEvent;
use crate::types::tracker::PhysicalInputTrackerKey;

pub fn input_update_actions(
	raw_input: Res<ResourceRawInput>,
	input_map: Res<ResourceInputMap>,
	mut action_state: ResMut<ResourceActionState>,
	tracking_state: Res<ResourceInputTrackingState>,
) {
	let mut keys_of_pairs = BTreeSet::new();
	for (action, binding) in &input_map.axis_pair_map {
		update_axis_pair(
			&raw_input,
			&mut action_state,
			&tracking_state,
			*action,
			binding,
			&mut keys_of_pairs,
		);
	}
	for (tracker_key, event) in &tracking_state.latest_physical_states {
		let skipped = keys_of_pairs.contains(&event.physical_input)
			|| tracking_state.consumed_inputs.contains(tracker_key)
			|| tracking_state.suppressed_keys.contains(tracker_key);
		if skipped {
			continue;
		}
		let lost_press = lost_press_of(&tracking_state, tracker_key, event);
		let latest = ActionChange {
			pressed: event.pressed,
			value: event.value,
			timestamp: event.timestamp,
			tick_start_timestamp: tracking_state.current_tick_start_ms,
			window: event.window,
		};
		let actions = [
			input_map_get_button_action(&input_map, event.physical_input),
			lone_axis_action(&input_map, event.physical_input),
		];
		for action in actions.into_iter().flatten() {
			if let Some(press) = lost_press {
				action_state_update(&mut action_state, action, event.device_id, press);
			}
			action_state_update(&mut action_state, action, event.device_id, latest);
		}
	}
}

/// The press of a button that went down and up again inside the frame: only the release is the newest event, but the press happened, so
/// it is applied first (the action is then pressed and released in the frame, and `just_pressed` with the latch sees it).
fn lost_press_of(
	tracking_state: &ResourceInputTrackingState,
	tracker_key: &PhysicalInputTrackerKey,
	latest: &RawInputEvent,
) -> Option<ActionChange> {
	if latest.pressed {
		return None;
	}
	let press = tracking_state.presses_this_frame.get(tracker_key)?;
	Some(ActionChange {
		pressed: true,
		value: press.value,
		timestamp: press.timestamp,
		tick_start_timestamp: tracking_state.current_tick_start_ms,
		window: press.window,
	})
}

/// The action of an analog input that is not part of any axis pair.
fn lone_axis_action(
	input_map: &ResourceInputMap,
	physical_input: PhysicalKey,
) -> Option<Action> {
	let action = input_map_get_axis_action(input_map, physical_input)?;
	let in_a_pair = input_map.axis_pair_map.contains_key(&action)
		|| input_map.axis_pair_map.values().any(|pair| pair.contains(physical_input));
	(!in_a_pair).then_some(action)
}

/// The newest value read for one axis of a pair, with the time and window of the event it came from.
#[derive(Default)]
struct AxisReading {
	x: f32,
	y: f32,
	timestamp: f64,
	window: Option<Entity>,
}

impl AxisReading {
	fn note_event(
		&mut self,
		timestamp: f64,
		window: Option<Entity>,
	) {
		if timestamp >= self.timestamp {
			self.timestamp = timestamp;
			self.window = window;
		}
	}
}

fn update_axis_pair(
	raw_input: &ResourceRawInput,
	action_state: &mut ResourceActionState,
	tracking_state: &ResourceInputTrackingState,
	action: Action,
	binding: &AxisPairBinding,
	keys_of_pairs: &mut BTreeSet<PhysicalKey>,
) {
	let keys: Vec<PhysicalKey> =
		[binding.x, binding.y, binding.up, binding.down, binding.left, binding.right]
			.into_iter()
			.flatten()
			.collect();
	let mut devices: BTreeSet<DeviceId> = tracking_state
		.latest_physical_states
		.keys()
		.filter(|tracker_key| keys.contains(&tracker_key.physical_input))
		.map(|tracker_key| tracker_key.device_id)
		.collect();
	keys_of_pairs.extend(keys);
	if let Some(entry) = action_state.state.iter().find(|entry| entry.action == action) {
		devices.extend(entry.devices.iter().map(|(device, _)| *device));
	}
	for device_id in devices {
		let reading = read_axis_pair(raw_input, tracking_state, binding, device_id);
		let timestamp = if reading.timestamp == 0.0 {
			tracking_state.current_now_ms
		} else {
			reading.timestamp
		};
		action_state_update_axis_pair(
			action_state,
			action,
			device_id,
			reading.x.clamp(-1.0, 1.0),
			reading.y.clamp(-1.0, 1.0),
			timestamp,
			reading.window,
		);
	}
}

fn read_axis_pair(
	raw_input: &ResourceRawInput,
	tracking_state: &ResourceInputTrackingState,
	binding: &AxisPairBinding,
	device_id: DeviceId,
) -> AxisReading {
	let tracker_of = |key: PhysicalKey| PhysicalInputTrackerKey {
		physical_input: key,
		device_id,
	};
	let mut reading = AxisReading::default();
	for (key, is_x) in [(binding.x, true), (binding.y, false)] {
		let Some(tracker_key) = key.map(tracker_of) else {
			continue;
		};
		if tracking_state.consumed_inputs.contains(&tracker_key) {
			continue;
		}
		if let Some(event) = tracking_state.latest_physical_states.get(&tracker_key) {
			if is_x {
				reading.x = event.value;
			} else {
				reading.y = event.value;
			}
			reading.note_event(event.timestamp, event.window);
		}
	}
	let digital: [(Option<PhysicalKey>, f32, bool); 4] = [
		(binding.right, 1.0, true),
		(binding.left, -1.0, true),
		(binding.up, 1.0, false),
		(binding.down, -1.0, false),
	];
	for (key, step, is_x) in digital {
		let Some(key) = key else {
			continue;
		};
		let tracker_key = tracker_of(key);
		if !raw_input.is_active(key) || tracking_state.consumed_inputs.contains(&tracker_key) {
			continue;
		}
		if is_x {
			reading.x += step;
		} else {
			reading.y += step;
		}
		if let Some(event) = tracking_state.latest_physical_states.get(&tracker_key) {
			reading.note_event(event.timestamp, event.window);
		}
	}
	reading
}
