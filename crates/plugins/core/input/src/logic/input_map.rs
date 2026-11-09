//! Adding bindings to the input map and looking them up.

use crate::ecs::resources::input_map::ResourceInputMap;
use crate::ecs::resources::timing_config::ResourceInputTimingConfig;
use crate::types::action::Action;
use crate::types::mapping::{
	AxisPairBindOptions, AxisPairBinding, ChordMapping, MappingDetails, MappingTimingOverride,
	TapHoldOpts,
};
use crate::types::physical_key::{Chord, PhysicalKey};

const FNV_OFFSET_BASIS: u64 = 14695981039346656037;
const FNV_PRIME: u64 = 1099511628211;

/// The key a chord is stored under: the same for the same keys in any order.
pub fn input_map_get_chord_key(chord: &Chord) -> u64 {
	let mut sorted = chord.clone();
	sorted.sort();
	sorted.iter().fold(FNV_OFFSET_BASIS, |hash, key| (hash ^ (*key as u64)).wrapping_mul(FNV_PRIME))
}

/// Binds one physical input to an action.
pub fn input_map_bind_button(
	input_map: &mut ResourceInputMap,
	action: Action,
	physical_input: PhysicalKey,
) {
	input_map.single_action_map.insert(physical_input, action);
}

/// Binds keys held together to an action. A chord of one key is a plain button binding; an empty chord binds nothing.
pub fn input_map_bind_chord(
	input_map: &mut ResourceInputMap,
	action: Action,
	chord: &Chord,
) {
	if chord.len() < 2 {
		if let Some(only) = chord.first() {
			input_map_bind_button(input_map, action, *only);
		}
		return;
	}
	input_map_bind_chord_taking(input_map, action, chord, chord);
}

/// Binds a chord that, while active, takes only `taken` of its keys from their plain bindings. One action may have several chords.
pub fn input_map_bind_chord_taking(
	input_map: &mut ResourceInputMap,
	action: Action,
	chord: &Chord,
	taken: &[PhysicalKey],
) {
	let chord_key = input_map_get_chord_key(chord);
	input_map.chord_action_map.insert(
		chord_key,
		ChordMapping {
			keys: chord.clone(),
			action,
			taken_keys: taken.to_vec(),
		},
	);
	input_map.keys_in_chords.extend(chord.iter().copied());
}

/// Binds one analog input (a mouse motion, a trigger, a stick) to an action.
pub fn input_map_bind_axis_single(
	input_map: &mut ResourceInputMap,
	action: Action,
	physical_input: PhysicalKey,
) {
	input_map.axis_action_map.insert(physical_input, action);
}

/// Binds several inputs to one two-axis action; the digital ones also count as button bindings.
pub fn input_map_bind_axis_pair(
	input_map: &mut ResourceInputMap,
	action: Action,
	options: &AxisPairBindOptions,
) {
	let binding = input_map.axis_pair_map.entry(action).or_default();
	if let Some(key) = options.analog_x {
		binding.x = Some(key);
		input_map.axis_action_map.insert(key, action);
	}
	if let Some(key) = options.analog_y {
		binding.y = Some(key);
		input_map.axis_action_map.insert(key, action);
	}
	if let Some(key) = options.digital_up {
		binding.up = Some(key);
		input_map.single_action_map.insert(key, action);
	}
	if let Some(key) = options.digital_down {
		binding.down = Some(key);
		input_map.single_action_map.insert(key, action);
	}
	if let Some(key) = options.digital_left {
		binding.left = Some(key);
		input_map.single_action_map.insert(key, action);
	}
	if let Some(key) = options.digital_right {
		binding.right = Some(key);
		input_map.single_action_map.insert(key, action);
	}
}

fn gesture_mapping(
	action: Action,
	options: &TapHoldOpts,
) -> MappingDetails {
	MappingDetails {
		action,
		timing_override: options
			.timing_override
			.as_ref()
			.map(timing_override_of)
			.unwrap_or_default(),
	}
}

fn timing_override_of(config: &ResourceInputTimingConfig) -> MappingTimingOverride {
	MappingTimingOverride {
		has_override: true,
		max_tap_duration_ms: config.max_tap_duration_ms,
		min_hold_duration_ms: config.min_hold_duration_ms,
		max_double_tap_interval_ms: config.max_double_tap_interval_ms,
	}
}

/// Binds a quick press and release to an action.
pub fn input_map_bind_tap(
	input_map: &mut ResourceInputMap,
	action: Action,
	physical_input: PhysicalKey,
	options: &TapHoldOpts,
) {
	input_map.tap_action_map.insert(physical_input, gesture_mapping(action, options));
}

/// Binds a sustained press to an action.
pub fn input_map_bind_hold(
	input_map: &mut ResourceInputMap,
	action: Action,
	physical_input: PhysicalKey,
	options: &TapHoldOpts,
) {
	input_map.hold_action_map.insert(physical_input, gesture_mapping(action, options));
}

/// Binds two taps in a row to an action.
pub fn input_map_bind_double_tap(
	input_map: &mut ResourceInputMap,
	action: Action,
	physical_input: PhysicalKey,
	options: &TapHoldOpts,
) {
	input_map.double_tap_action_map.insert(physical_input, gesture_mapping(action, options));
}

pub fn input_map_get_button_action(
	input_map: &ResourceInputMap,
	physical_input: PhysicalKey,
) -> Option<Action> {
	input_map.single_action_map.get(&physical_input).copied()
}

/// The action of a chord; none for fewer than two keys.
pub fn input_map_get_chord_action(
	input_map: &ResourceInputMap,
	chord: &Chord,
) -> Option<Action> {
	if chord.len() < 2 {
		return None;
	}
	input_map.chord_action_map.get(&input_map_get_chord_key(chord)).map(|mapping| mapping.action)
}

pub fn input_map_get_axis_action(
	input_map: &ResourceInputMap,
	physical_input: PhysicalKey,
) -> Option<Action> {
	input_map.axis_action_map.get(&physical_input).copied()
}

pub fn input_map_get_axis_pair_inputs(
	input_map: &ResourceInputMap,
	action: Action,
) -> Option<&AxisPairBinding> {
	input_map.axis_pair_map.get(&action)
}

pub fn input_map_get_tap_details(
	input_map: &ResourceInputMap,
	physical_input: PhysicalKey,
) -> Option<&MappingDetails> {
	input_map.tap_action_map.get(&physical_input)
}

pub fn input_map_get_hold_details(
	input_map: &ResourceInputMap,
	physical_input: PhysicalKey,
) -> Option<&MappingDetails> {
	input_map.hold_action_map.get(&physical_input)
}

pub fn input_map_get_double_tap_details(
	input_map: &ResourceInputMap,
	physical_input: PhysicalKey,
) -> Option<&MappingDetails> {
	input_map.double_tap_action_map.get(&physical_input)
}

pub fn input_map_is_key_in_chord(
	input_map: &ResourceInputMap,
	key: PhysicalKey,
) -> bool {
	input_map.keys_in_chords.contains(&key)
}

/// All chords, in the order of their keys.
pub fn input_map_get_all_chords(input_map: &ResourceInputMap) -> Vec<&ChordMapping> {
	input_map.chord_action_map.values().collect()
}

/// Removes every binding.
pub fn input_map_clear(input_map: &mut ResourceInputMap) {
	*input_map = ResourceInputMap::default();
}
