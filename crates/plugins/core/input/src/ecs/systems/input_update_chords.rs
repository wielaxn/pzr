//! Input stage: chords whose keys are all down become active, and take their keys away from the single-key actions. A chord that
//! is no longer down releases its action; an action may have several chords and is down while any one of them is.

use std::collections::{BTreeMap, BTreeSet};

use pz_entities::hecs::Entity;
use pz_entities::{Res, ResMut};

use crate::ecs::resources::action_state::ResourceActionState;
use crate::ecs::resources::input_map::ResourceInputMap;
use crate::ecs::resources::tracking_state::ResourceInputTrackingState;
use crate::logic::action_state::{ActionChange, action_state_update};
use crate::logic::input_map::input_map_get_all_chords;
use crate::types::action::ActionDevice;
use crate::types::device::DeviceId;
use crate::types::mapping::ChordMapping;
use crate::types::physical_key::PhysicalKey;
use crate::types::tracker::PhysicalInputTrackerKey;

pub fn input_update_chords(
	input_map: Res<ResourceInputMap>,
	mut action_state: ResMut<ResourceActionState>,
	mut tracking_state: ResMut<ResourceInputTrackingState>,
) {
	let pressed_per_device = pressed_keys_per_device(&tracking_state);
	let mut chords = input_map_get_all_chords(&input_map);
	chords.sort_by_key(|mapping| std::cmp::Reverse(mapping.keys.len()));
	let mut active_now = BTreeSet::new();
	for mapping in chords {
		for (device_id, pressed_keys) in &pressed_per_device {
			let reading = read_chord(&tracking_state, mapping, *device_id, pressed_keys);
			if reading.fully_active {
				activate_chord(
					&mut action_state,
					&mut tracking_state,
					mapping,
					*device_id,
					&reading,
				);
				active_now.insert(ActionDevice {
					action: mapping.action,
					device_id: *device_id,
				});
			}
		}
	}
	release_chords_that_ended(&mut action_state, &mut tracking_state, active_now);
}

fn pressed_keys_per_device(
	tracking_state: &ResourceInputTrackingState
) -> BTreeMap<DeviceId, BTreeSet<PhysicalKey>> {
	let mut per_device: BTreeMap<DeviceId, BTreeSet<PhysicalKey>> = BTreeMap::new();
	for (key, state) in &tracking_state.physical_input_tracker {
		if state.currently_pressed {
			per_device.entry(key.device_id).or_default().insert(key.physical_input);
		}
	}
	per_device
}

/// Whether every key of the chord is down on the device and none was taken by a longer chord; also the latest press among them and
/// the window it came from.
struct ChordReading {
	fully_active: bool,
	latest_event_time: f64,
	latest_window: Option<Entity>,
}

fn read_chord(
	tracking_state: &ResourceInputTrackingState,
	mapping: &ChordMapping,
	device_id: DeviceId,
	pressed_keys: &BTreeSet<PhysicalKey>,
) -> ChordReading {
	let mut reading = ChordReading {
		fully_active: true,
		latest_event_time: 0.0,
		latest_window: None,
	};
	for required in &mapping.keys {
		let tracker_key = PhysicalInputTrackerKey {
			physical_input: *required,
			device_id,
		};
		if !pressed_keys.contains(required) || tracking_state.consumed_inputs.contains(&tracker_key)
		{
			reading.fully_active = false;
			break;
		}
		let Some(timing) = tracking_state.physical_input_tracker.get(&tracker_key) else {
			continue;
		};
		if timing.press_start_time >= reading.latest_event_time {
			reading.latest_event_time = timing.press_start_time;
			if let Some(latest) = tracking_state.latest_physical_states.get(&tracker_key) {
				reading.latest_window = latest.window;
			}
		}
	}
	if reading.latest_event_time == 0.0 {
		reading.latest_event_time = tracking_state.current_now_ms;
	}
	reading
}

/// Holds the chord's action down and takes the chord's keys from the plain bindings.
fn activate_chord(
	action_state: &mut ResourceActionState,
	tracking_state: &mut ResourceInputTrackingState,
	mapping: &ChordMapping,
	device_id: DeviceId,
	reading: &ChordReading,
) {
	action_state_update(
		action_state,
		mapping.action,
		device_id,
		ActionChange {
			pressed: true,
			value: 1.0,
			timestamp: reading.latest_event_time,
			tick_start_timestamp: tracking_state.current_tick_start_ms,
			window: reading.latest_window,
		},
	);
	for taken in &mapping.taken_keys {
		let tracker_key = PhysicalInputTrackerKey {
			physical_input: *taken,
			device_id,
		};
		tracking_state.consumed_inputs.insert(tracker_key);
		tracking_state.suppressed_keys.insert(tracker_key);
	}
}

/// Releases the actions a chord held in the last frame and no chord holds now. An action of one device that a plain key holds is not
/// touched, and an action with several chords stays down while any one of them is.
fn release_chords_that_ended(
	action_state: &mut ResourceActionState,
	tracking_state: &mut ResourceInputTrackingState,
	active_now: BTreeSet<ActionDevice>,
) {
	let ended: Vec<ActionDevice> =
		tracking_state.held_by_chord.difference(&active_now).copied().collect();
	for held in ended {
		action_state_update(
			action_state,
			held.action,
			held.device_id,
			ActionChange {
				pressed: false,
				value: 0.0,
				timestamp: tracking_state.current_now_ms,
				tick_start_timestamp: tracking_state.current_tick_start_ms,
				window: None,
			},
		);
	}
	tracking_state.held_by_chord = active_now;
}
