//! Reading and updating the state of actions.

use pz_entities::hecs::Entity;

use crate::ecs::resources::action_state::{ActionStateEntry, ResourceActionState};
use crate::types::action::Action;
use crate::types::action_data::{ActionData, HighestValueResult};
use crate::types::device::DeviceId;

/// The first axis pair that is not at rest, taking the devices in order of their numbers.
#[derive(Debug, Clone, Copy)]
pub struct AxisPairResult {
	pub pair: [f32; 2],
	pub device_id: DeviceId,
	pub window: Option<Entity>,
	pub timestamp: f64,
}

fn entry_of(
	state: &ResourceActionState,
	action: Action,
) -> Option<&ActionStateEntry> {
	state.state.iter().find(|entry| entry.action == action)
}

fn entry_of_mut(
	state: &mut ResourceActionState,
	action: Action,
) -> Option<&mut ActionStateEntry> {
	state.state.iter_mut().find(|entry| entry.action == action)
}

pub fn action_state_get_data(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> Option<&ActionData> {
	entry_of(state, action)?
		.devices
		.iter()
		.find(|(device, _)| *device == device_id)
		.map(|(_, data)| data)
}

fn data_mut(
	state: &mut ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> Option<&mut ActionData> {
	entry_of_mut(state, action)?
		.devices
		.iter_mut()
		.find(|(device, _)| *device == device_id)
		.map(|(_, data)| data)
}

/// The data of an action on a device, made when there is none yet.
pub fn action_state_ensure_entry(
	state: &mut ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> &mut ActionData {
	let place = match state.state.iter().position(|entry| entry.action == action) {
		Some(place) => place,
		None => {
			state.state.push(ActionStateEntry {
				action,
				devices: Vec::new(),
			});
			state.state.len() - 1
		}
	};
	let devices = &mut state.state[place].devices;
	let slot = match devices.iter().position(|(device, _)| *device == device_id) {
		Some(slot) => slot,
		None => {
			devices.push((device_id, ActionData::default()));
			devices.len() - 1
		}
	};
	&mut devices[slot].1
}

fn flag_of(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
	flag: impl Fn(&ActionData) -> bool,
) -> bool {
	action_state_get_data(state, action, device_id).is_some_and(flag)
}

pub fn action_state_pressed(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> bool {
	flag_of(state, action, device_id, |data| data.pressed)
}

/// Whether the action became active this frame; with `include_latched`, also earlier in the frame being collected.
pub fn action_state_just_pressed(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
	include_latched: bool,
) -> bool {
	flag_of(state, action, device_id, |data| {
		data.just_pressed || (include_latched && data.just_pressed_latched)
	})
}

pub fn action_state_just_released(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
	include_latched: bool,
) -> bool {
	flag_of(state, action, device_id, |data| {
		data.just_released || (include_latched && data.just_released_latched)
	})
}

pub fn action_state_value(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> f32 {
	action_state_get_data(state, action, device_id).map_or(0.0, |data| data.value)
}

pub fn action_state_window(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> Option<Entity> {
	action_state_get_data(state, action, device_id).and_then(|data| data.window)
}

pub fn action_state_axis_pair(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> Option<[f32; 2]> {
	action_state_get_data(state, action, device_id).map(|data| data.axis_pair)
}

pub fn action_state_just_tapped(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> bool {
	flag_of(state, action, device_id, |data| data.just_tapped)
}

pub fn action_state_just_double_tapped(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> bool {
	flag_of(state, action, device_id, |data| data.just_double_tapped)
}

pub fn action_state_is_holding(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> bool {
	flag_of(state, action, device_id, |data| data.is_holding)
}

pub fn action_state_just_started_holding(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> bool {
	flag_of(state, action, device_id, |data| data.just_started_holding)
}

pub fn action_state_just_stopped_holding(
	state: &ResourceActionState,
	action: Action,
	device_id: DeviceId,
) -> bool {
	flag_of(state, action, device_id, |data| data.just_stopped_holding)
}

fn any_device(
	state: &ResourceActionState,
	action: Action,
	flag: impl Fn(&ActionData) -> bool,
) -> bool {
	entry_of(state, action).is_some_and(|entry| entry.devices.iter().any(|(_, data)| flag(data)))
}

pub fn action_state_any_pressed(
	state: &ResourceActionState,
	action: Action,
) -> bool {
	any_device(state, action, |data| data.pressed)
}

pub fn action_state_any_just_pressed(
	state: &ResourceActionState,
	action: Action,
	include_latched: bool,
) -> bool {
	any_device(state, action, |data| {
		data.just_pressed || (include_latched && data.just_pressed_latched)
	})
}

pub fn action_state_any_just_released(
	state: &ResourceActionState,
	action: Action,
	include_latched: bool,
) -> bool {
	any_device(state, action, |data| {
		data.just_released || (include_latched && data.just_released_latched)
	})
}

/// The device with the largest absolute value for the action; on a tie, the lowest device number.
pub fn action_state_get_highest_value(
	state: &ResourceActionState,
	action: Action,
) -> Option<HighestValueResult> {
	let entry = entry_of(state, action)?;
	let mut best: Option<HighestValueResult> = None;
	for (device_id, data) in &entry.devices {
		let better = match &best {
			None => true,
			Some(current) => {
				data.value.abs() > current.value.abs()
					|| (data.value.abs() == current.value.abs() && *device_id < current.device_id)
			}
		};
		if better {
			best = Some(HighestValueResult {
				value: data.value,
				device_id: *device_id,
				window: data.window,
			});
		}
	}
	best
}

/// The first axis pair that is not at rest, taking the devices in order of their numbers.
pub fn action_state_get_first_axis_pair(
	state: &ResourceActionState,
	action: Action,
) -> Option<AxisPairResult> {
	let entry = entry_of(state, action)?;
	let mut devices: Vec<&(DeviceId, ActionData)> = entry.devices.iter().collect();
	devices.sort_by_key(|(device, _)| *device);
	devices.into_iter().find(|(_, data)| data.axis_pair != [0.0, 0.0]).map(|(device_id, data)| {
		AxisPairResult {
			pair: data.axis_pair,
			device_id: *device_id,
			window: data.window,
			timestamp: data.timestamp,
		}
	})
}

/// The devices that currently hold the action down.
pub fn action_state_get_active_devices(
	state: &ResourceActionState,
	action: Action,
) -> Vec<DeviceId> {
	entry_of(state, action).map_or_else(Vec::new, |entry| {
		entry.devices.iter().filter(|(_, data)| data.pressed).map(|(device, _)| *device).collect()
	})
}

/// One change of an action: whether it is active, its value, when it happened and which window received the input.
#[derive(Debug, Clone, Copy)]
pub struct ActionChange {
	pub pressed: bool,
	pub value: f32,
	/// Milliseconds on the input clock.
	pub timestamp: f64,
	/// Where the frame being processed began; offsets inside the frame count from it. Zero records no offset.
	pub tick_start_timestamp: f64,
	pub window: Option<Entity>,
}

/// Records a change of an action. An older event than the last one recorded is ignored.
pub fn action_state_update(
	state: &mut ResourceActionState,
	action: Action,
	device_id: DeviceId,
	change: ActionChange,
) {
	let data = action_state_ensure_entry(state, action, device_id);
	if change.timestamp < data.timestamp && data.timestamp != 0.0 {
		return;
	}
	let previously_pressed = data.pressed;
	data.pressed = change.pressed;
	data.value = if change.pressed {
		change.value
	} else {
		0.0
	};
	data.timestamp = change.timestamp;
	if change.window.is_some() {
		data.window = change.window;
	}
	if change.tick_start_timestamp > 0.0 {
		data.subtick_offsets
			.push(offset_microseconds(change.timestamp, change.tick_start_timestamp));
	}
	if !previously_pressed && change.pressed {
		data.just_pressed = true;
		data.just_pressed_latched = true;
		data.just_released = false;
		data.unconsumed_presses += 1;
	} else if previously_pressed && !change.pressed {
		data.just_released = true;
		data.just_released_latched = true;
		data.just_pressed = false;
		data.unconsumed_releases += 1;
	}
}

/// Microseconds from the start of the frame to `timestamp`, never negative.
pub fn offset_microseconds(
	timestamp: f64,
	tick_start_timestamp: f64,
) -> u32 {
	let offset_ms = (timestamp - tick_start_timestamp).max(0.0);
	(offset_ms * 1000.0) as u32
}

/// Records the position of a two-axis action.
pub fn action_state_update_axis_pair(
	state: &mut ResourceActionState,
	action: Action,
	device_id: DeviceId,
	x: f32,
	y: f32,
	timestamp: f64,
	window: Option<Entity>,
) {
	let data = action_state_ensure_entry(state, action, device_id);
	if timestamp >= data.timestamp {
		data.axis_pair = [x, y];
		data.timestamp = timestamp;
		if window.is_some() {
			data.window = window;
		}
	}
}

/// Clears what lasts one frame, before the new frame's events are processed.
pub fn action_state_pre_update(state: &mut ResourceActionState) {
	for entry in &mut state.state {
		for (_, data) in &mut entry.devices {
			data.just_pressed = false;
			data.just_released = false;
			data.just_tapped = false;
			data.just_double_tapped = false;
			data.just_started_holding = false;
			data.just_stopped_holding = false;
			data.subtick_offsets.clear();
			if !data.pressed {
				data.value = 0.0;
			}
		}
	}
}

/// Clears the latched flags, which last until the next frame's cleanup.
pub fn action_state_reset_latched(state: &mut ResourceActionState) {
	for entry in &mut state.state {
		for (_, data) in &mut entry.devices {
			data.just_pressed_latched = false;
			data.just_released_latched = false;
		}
	}
}

pub fn action_state_clear(state: &mut ResourceActionState) {
	state.state.clear();
}

/// Takes the pending count of one kind on one device: true when there was one, and the count is zero afterwards.
fn consume(
	state: &mut ResourceActionState,
	action: Action,
	device_id: DeviceId,
	counter: impl Fn(&mut ActionData) -> &mut u32,
) -> bool {
	let Some(data) = data_mut(state, action, device_id) else {
		return false;
	};
	let pending = counter(data);
	let had_one = *pending > 0;
	*pending = 0;
	had_one
}

/// Takes the pending counts of one kind on every device.
fn consume_any(
	state: &mut ResourceActionState,
	action: Action,
	counter: impl Fn(&mut ActionData) -> &mut u32,
) -> bool {
	let Some(entry) = entry_of_mut(state, action) else {
		return false;
	};
	let mut consumed = false;
	for (_, data) in &mut entry.devices {
		let pending = counter(data);
		consumed |= *pending > 0;
		*pending = 0;
	}
	consumed
}

macro_rules! consume_pair {
	($one:ident, $any:ident, $field:ident) => {
		pub fn $one(
			state: &mut ResourceActionState,
			action: Action,
			device_id: DeviceId,
		) -> bool {
			consume(state, action, device_id, |data| &mut data.$field)
		}

		pub fn $any(
			state: &mut ResourceActionState,
			action: Action,
		) -> bool {
			consume_any(state, action, |data| &mut data.$field)
		}
	};
}

consume_pair!(
	action_state_consume_just_pressed,
	action_state_consume_any_just_pressed,
	unconsumed_presses
);
consume_pair!(
	action_state_consume_just_released,
	action_state_consume_any_just_released,
	unconsumed_releases
);
consume_pair!(
	action_state_consume_just_tapped,
	action_state_consume_any_just_tapped,
	unconsumed_taps
);
consume_pair!(
	action_state_consume_just_double_tapped,
	action_state_consume_any_just_double_tapped,
	unconsumed_double_taps
);
consume_pair!(
	action_state_consume_just_started_holding,
	action_state_consume_any_just_started_holding,
	unconsumed_hold_starts
);
consume_pair!(
	action_state_consume_just_stopped_holding,
	action_state_consume_any_just_stopped_holding,
	unconsumed_hold_stops
);
