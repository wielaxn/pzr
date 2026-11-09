//! Keys that count only while modifier keys are held: either side of the modifier meets it, the key is taken from its plain binding
//! while the modified one is down, and the modifier keys keep their own actions.

mod common;

use common::*;
use pz_input::logic::action_state::*;
use pz_input::logic::input_map::*;
use pz_input::{
	Action, DEVICE_ID_KEYBOARD, ModifierSet, PhysicalKey, action_enum, input_map_bind_modified_key,
};

#[derive(Clone, Copy)]
enum Binding {
	Zoom,
	Walk,
	Run,
}
action_enum!(Binding);

const SHIFT: ModifierSet = ModifierSet {
	shift: true,
	control: false,
	alt: false,
};

fn pressed(
	runner: &pz_entities::Runner,
	which: Binding,
) -> bool {
	with_state(runner, |state| action_state_pressed(state, Action::of(which), DEVICE_ID_KEYBOARD))
}

fn key_event(
	runner: &pz_entities::Runner,
	key: PhysicalKey,
	down: bool,
	at: f64,
) {
	push(runner, button(key, down, at, DEVICE_ID_KEYBOARD));
}

fn runner_with_shift_equal() -> pz_entities::Runner {
	let runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_modified_key(map, Action::of(Binding::Zoom), SHIFT, PhysicalKey::KeyEqual);
	});
	runner
}

#[test]
fn the_key_with_the_modifier_triggers_and_neither_alone_does() {
	let mut runner = runner_with_shift_equal();
	key_event(&runner, PhysicalKey::KeyEqual, true, 1000.0);
	run_frame(&mut runner, 1000.0);
	assert!(!pressed(&runner, Binding::Zoom), "the key alone does nothing");
	key_event(&runner, PhysicalKey::KeyEqual, false, 1010.0);
	key_event(&runner, PhysicalKey::KeyShiftLeft, true, 1020.0);
	run_frame(&mut runner, 1020.0);
	assert!(!pressed(&runner, Binding::Zoom), "the modifier alone does nothing");
	key_event(&runner, PhysicalKey::KeyEqual, true, 1030.0);
	run_frame(&mut runner, 1030.0);
	assert!(pressed(&runner, Binding::Zoom));
	with_state(&runner, |state| {
		assert!(action_state_just_pressed(
			state,
			Action::of(Binding::Zoom),
			DEVICE_ID_KEYBOARD,
			true
		));
	});
}

#[test]
fn either_shift_meets_the_modifier() {
	let mut runner = runner_with_shift_equal();
	key_event(&runner, PhysicalKey::KeyShiftRight, true, 1000.0);
	key_event(&runner, PhysicalKey::KeyEqual, true, 1001.0);
	run_frame(&mut runner, 1001.0);
	assert!(pressed(&runner, Binding::Zoom));
}

#[test]
fn the_action_ends_when_the_key_or_the_last_modifier_is_let_go() {
	let mut runner = runner_with_shift_equal();
	key_event(&runner, PhysicalKey::KeyShiftLeft, true, 1000.0);
	key_event(&runner, PhysicalKey::KeyShiftRight, true, 1000.0);
	key_event(&runner, PhysicalKey::KeyEqual, true, 1001.0);
	run_frame(&mut runner, 1001.0);
	assert!(pressed(&runner, Binding::Zoom), "both shifts and the key");
	key_event(&runner, PhysicalKey::KeyShiftLeft, false, 1010.0);
	run_frame(&mut runner, 1010.0);
	assert!(pressed(&runner, Binding::Zoom), "the right shift still meets the modifier");
	key_event(&runner, PhysicalKey::KeyShiftRight, false, 1020.0);
	run_frame(&mut runner, 1020.0);
	assert!(!pressed(&runner, Binding::Zoom));
	key_event(&runner, PhysicalKey::KeyShiftLeft, true, 1030.0);
	run_frame(&mut runner, 1030.0);
	assert!(pressed(&runner, Binding::Zoom), "the key is still down");
	key_event(&runner, PhysicalKey::KeyEqual, false, 1040.0);
	run_frame(&mut runner, 1040.0);
	assert!(!pressed(&runner, Binding::Zoom));
}

#[test]
fn the_modifier_key_keeps_its_own_action_and_the_plain_binding_of_the_key_gives_way() {
	let mut runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_button(map, Action::of(Binding::Run), PhysicalKey::KeyShiftLeft);
		input_map_bind_button(map, Action::of(Binding::Walk), PhysicalKey::KeyEqual);
		input_map_bind_modified_key(map, Action::of(Binding::Zoom), SHIFT, PhysicalKey::KeyEqual);
	});
	key_event(&runner, PhysicalKey::KeyShiftLeft, true, 1000.0);
	key_event(&runner, PhysicalKey::KeyEqual, true, 1001.0);
	run_frame(&mut runner, 1001.0);
	assert!(pressed(&runner, Binding::Zoom));
	assert!(pressed(&runner, Binding::Run), "shift still runs while a shift key is held");
	assert!(!pressed(&runner, Binding::Walk), "the key with shift is not the plain key");
}

#[test]
fn a_plain_binding_works_while_a_modifier_is_held_when_no_modified_variant_exists() {
	let mut runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_button(map, Action::of(Binding::Walk), PhysicalKey::KeyW);
		input_map_bind_modified_key(map, Action::of(Binding::Zoom), SHIFT, PhysicalKey::KeyEqual);
	});
	key_event(&runner, PhysicalKey::KeyShiftLeft, true, 1000.0);
	key_event(&runner, PhysicalKey::KeyW, true, 1001.0);
	run_frame(&mut runner, 1001.0);
	assert!(pressed(&runner, Binding::Walk));
}

#[test]
fn a_modifier_key_as_the_key_is_a_plain_binding() {
	let mut map = pz_input::ResourceInputMap::default();
	input_map_bind_modified_key(
		&mut map,
		Action::of(Binding::Run),
		SHIFT,
		PhysicalKey::KeyShiftLeft,
	);
	assert_eq!(
		input_map_get_button_action(&map, PhysicalKey::KeyShiftLeft),
		Some(Action::of(Binding::Run))
	);
	assert!(map.chord_action_map.is_empty());
}

#[test]
fn every_choice_of_left_and_right_modifier_is_a_chord() {
	let mut map = pz_input::ResourceInputMap::default();
	let both = ModifierSet {
		shift: true,
		control: true,
		alt: false,
	};
	input_map_bind_modified_key(&mut map, Action::of(Binding::Zoom), both, PhysicalKey::KeyEqual);
	assert_eq!(map.chord_action_map.len(), 4);
}

#[test]
fn a_plain_key_of_the_same_action_is_not_released_by_the_modified_one_being_up() {
	let mut runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_button(map, Action::of(Binding::Zoom), PhysicalKey::KeyMinus);
		input_map_bind_modified_key(map, Action::of(Binding::Zoom), SHIFT, PhysicalKey::KeyEqual);
	});
	key_event(&runner, PhysicalKey::KeyMinus, true, 1000.0);
	run_frame(&mut runner, 1000.0);
	run_frame(&mut runner, 1016.0);
	assert!(pressed(&runner, Binding::Zoom));
}
