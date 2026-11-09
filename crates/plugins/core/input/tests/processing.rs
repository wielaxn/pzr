//! The frame's processing (el's `input_core/processing` cases: raw input, chords, gestures, relative reset), plus the mouse state.

mod common;

use common::*;
use pz_input::logic::action_state::*;
use pz_input::logic::input_map::*;
use pz_input::{
	Action, DEVICE_ID_KEYBOARD, DEVICE_ID_MOUSE, DeviceId, PhysicalKey, RawInputEvent,
	ResourceMouseState, TapHoldOpts, action_enum,
};

#[derive(Clone, Copy)]
enum InputAction {
	Fire,
	Throttle,
	WalkForward,
	RunForward,
	TapAttack,
	DoubleAttack,
	HeavyAttack,
	LookX,
}
action_enum!(InputAction);

fn action(which: InputAction) -> Action {
	Action::of(which)
}

#[test]
fn a_raw_button_press_becomes_action_state() {
	let mut runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_button(map, action(InputAction::Fire), PhysicalKey::MouseButtonLeft)
	});
	push(&runner, button(PhysicalKey::MouseButtonLeft, true, 1000.0, DEVICE_ID_MOUSE));
	run_frame(&mut runner, 1000.0);
	with_state(&runner, |state| {
		let fire = action(InputAction::Fire);
		assert!(action_state_pressed(state, fire, DEVICE_ID_MOUSE));
		assert!(action_state_just_pressed(state, fire, DEVICE_ID_MOUSE, true));
		assert!((action_state_value(state, fire, DEVICE_ID_MOUSE) - 1.0).abs() < 1e-6);
	});
}

/// A key pressed and let go again inside one frame is up when the frame ends, but it was pressed: the latched press and the count of
/// presses the game has not taken yet show it (a short tap on a slow frame must not be lost).
#[test]
fn a_tap_shorter_than_a_frame_still_counts_as_a_press() {
	let mut runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_button(map, action(InputAction::Fire), PhysicalKey::MouseButtonLeft)
	});
	push(&runner, button(PhysicalKey::MouseButtonLeft, true, 1000.0, DEVICE_ID_MOUSE));
	push(&runner, button(PhysicalKey::MouseButtonLeft, false, 1004.0, DEVICE_ID_MOUSE));
	run_frame(&mut runner, 1016.0);
	with_state(&runner, |state| {
		let fire = action(InputAction::Fire);
		assert!(!action_state_pressed(state, fire, DEVICE_ID_MOUSE));
		assert!(action_state_just_pressed(state, fire, DEVICE_ID_MOUSE, true));
		assert!(action_state_just_released(state, fire, DEVICE_ID_MOUSE, true));
	});
}

#[test]
fn just_released_is_true_in_the_frame_with_the_release() {
	let mut runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_button(map, action(InputAction::Fire), PhysicalKey::MouseButtonLeft)
	});
	push(&runner, button(PhysicalKey::MouseButtonLeft, true, 1000.0, DEVICE_ID_MOUSE));
	run_frame(&mut runner, 1000.0);
	push(&runner, button(PhysicalKey::MouseButtonLeft, false, 1016.0, DEVICE_ID_MOUSE));
	run_frame(&mut runner, 1016.0);
	with_state(&runner, |state| {
		let fire = action(InputAction::Fire);
		assert!(!action_state_pressed(state, fire, DEVICE_ID_MOUSE));
		assert!(!action_state_just_pressed(state, fire, DEVICE_ID_MOUSE, false));
		assert!(action_state_just_released(state, fire, DEVICE_ID_MOUSE, true));
	});
}

#[test]
fn an_analog_value_is_captured_as_it_came() {
	let mut runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_axis_single(
			map,
			action(InputAction::Throttle),
			PhysicalKey::GamepadRightTrigger,
		)
	});
	push(
		&runner,
		RawInputEvent::analog(PhysicalKey::GamepadRightTrigger, 0.45, 1000.0, DeviceId(1)),
	);
	run_frame(&mut runner, 1000.0);
	with_state(&runner, |state| {
		assert!(
			(action_state_value(state, action(InputAction::Throttle), DeviceId(1)) - 0.45).abs()
				< 1e-6
		);
	});
}

#[test]
fn a_chord_fires_and_takes_its_keys_from_the_single_key_actions() {
	let mut runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_button(map, action(InputAction::WalkForward), PhysicalKey::KeyW);
		let chord = vec![PhysicalKey::KeyShiftLeft, PhysicalKey::KeyW];
		input_map_bind_chord(map, action(InputAction::RunForward), &chord);
	});
	push(&runner, button(PhysicalKey::KeyShiftLeft, true, 1000.0, DEVICE_ID_KEYBOARD));
	push(&runner, button(PhysicalKey::KeyW, true, 1001.0, DEVICE_ID_KEYBOARD));
	run_frame(&mut runner, 1001.0);
	with_state(&runner, |state| {
		assert!(action_state_pressed(state, action(InputAction::RunForward), DEVICE_ID_KEYBOARD));
		assert!(!action_state_pressed(state, action(InputAction::WalkForward), DEVICE_ID_KEYBOARD));
	});
}

fn gesture_runner() -> pz_entities::Runner {
	let runner = input_runner();
	fast_timing(&runner);
	bind(&runner, |map| {
		let options = TapHoldOpts::default();
		input_map_bind_tap(
			map,
			action(InputAction::TapAttack),
			PhysicalKey::MouseButtonLeft,
			&options,
		);
		input_map_bind_double_tap(
			map,
			action(InputAction::DoubleAttack),
			PhysicalKey::MouseButtonLeft,
			&options,
		);
		input_map_bind_hold(
			map,
			action(InputAction::HeavyAttack),
			PhysicalKey::MouseButtonLeft,
			&options,
		);
	});
	runner
}

fn left(
	pressed: bool,
	at: f64,
) -> RawInputEvent {
	button(PhysicalKey::MouseButtonLeft, pressed, at, DEVICE_ID_MOUSE)
}

#[test]
fn a_quick_press_and_release_is_a_tap_and_not_a_hold() {
	let mut runner = gesture_runner();
	push(&runner, left(true, 1000.0));
	run_frame(&mut runner, 1000.0);
	push(&runner, left(false, 1002.0));
	run_frame(&mut runner, 1002.0);
	with_state(&runner, |state| {
		assert!(action_state_just_tapped(state, action(InputAction::TapAttack), DEVICE_ID_MOUSE));
		assert!(!action_state_is_holding(state, action(InputAction::HeavyAttack), DEVICE_ID_MOUSE));
	});
}

#[test]
fn a_press_that_lasts_becomes_a_hold() {
	let mut runner = gesture_runner();
	push(&runner, left(true, 1000.0));
	run_frame(&mut runner, 1000.0);
	run_frame(&mut runner, 1035.0);
	with_state(&runner, |state| {
		let heavy = action(InputAction::HeavyAttack);
		assert!(action_state_just_started_holding(state, heavy, DEVICE_ID_MOUSE));
		assert!(action_state_is_holding(state, heavy, DEVICE_ID_MOUSE));
	});
}

#[test]
fn two_quick_taps_are_a_double_tap() {
	let mut runner = gesture_runner();
	push(&runner, left(true, 1000.0));
	run_frame(&mut runner, 1000.0);
	push(&runner, left(false, 1002.0));
	run_frame(&mut runner, 1002.0);
	push(&runner, left(true, 1007.0));
	run_frame(&mut runner, 1007.0);
	with_state(&runner, |state| {
		assert!(action_state_just_double_tapped(
			state,
			action(InputAction::DoubleAttack),
			DEVICE_ID_MOUSE
		));
	});
}

#[test]
fn relative_mouse_movement_goes_back_to_zero_in_a_frame_without_input() {
	let mut runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_axis_single(map, action(InputAction::LookX), PhysicalKey::MouseMoveX)
	});
	push(&runner, RawInputEvent::analog(PhysicalKey::MouseMoveX, 45.5, 1000.0, DEVICE_ID_MOUSE));
	run_frame(&mut runner, 1000.0);
	with_state(&runner, |state| {
		assert!(
			(action_state_value(state, action(InputAction::LookX), DEVICE_ID_MOUSE) - 45.5).abs()
				< 1e-6
		);
	});
	run_frame(&mut runner, 1016.0);
	with_state(&runner, |state| {
		assert!(
			action_state_value(state, action(InputAction::LookX), DEVICE_ID_MOUSE).abs() < 1e-6
		);
	});
}

#[test]
fn two_motions_in_one_frame_add_up() {
	let mut runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_axis_single(map, action(InputAction::LookX), PhysicalKey::MouseMoveX)
	});
	push(&runner, RawInputEvent::analog(PhysicalKey::MouseMoveX, 10.0, 1000.0, DEVICE_ID_MOUSE));
	push(&runner, RawInputEvent::analog(PhysicalKey::MouseMoveX, 5.0, 1001.0, DEVICE_ID_MOUSE));
	run_frame(&mut runner, 1001.0);
	with_state(&runner, |state| {
		assert!(
			(action_state_value(state, action(InputAction::LookX), DEVICE_ID_MOUSE) - 15.0).abs()
				< 1e-6
		);
	});
}

#[test]
fn the_mouse_state_keeps_where_a_press_began_and_each_wheel_step() {
	let mut runner = input_runner();
	push(
		&runner,
		RawInputEvent::analog(PhysicalKey::MousePositionX, 400.0, 1000.0, DEVICE_ID_MOUSE),
	);
	push(
		&runner,
		RawInputEvent::analog(PhysicalKey::MousePositionY, 300.0, 1000.0, DEVICE_ID_MOUSE),
	);
	push(&runner, left(true, 1001.0));
	push(
		&runner,
		RawInputEvent::analog(PhysicalKey::MousePositionX, 450.0, 1002.0, DEVICE_ID_MOUSE),
	);
	push(&runner, RawInputEvent::analog(PhysicalKey::MouseWheelY, 1.0, 1002.0, DEVICE_ID_MOUSE));
	push(&runner, RawInputEvent::analog(PhysicalKey::MouseWheelY, -1.0, 1003.0, DEVICE_ID_MOUSE));
	run_frame(&mut runner, 1003.0);
	let mouse = runner.resources.read::<ResourceMouseState>().expect("mouse");
	assert!(mouse.is_down(PhysicalKey::MouseButtonLeft));
	assert_eq!(mouse.pressed_at(PhysicalKey::MouseButtonLeft), Some((400.0, 300.0)));
	assert_eq!((mouse.x, mouse.y), (450.0, 300.0));
	assert_eq!(mouse.wheel_steps, vec![1.0, -1.0]);
}

#[test]
fn raw_events_are_dropped_at_the_end_of_the_frame() {
	let mut runner = input_runner();
	push(&runner, left(true, 1000.0));
	run_frame(&mut runner, 1000.0);
	let raw = runner.resources.read::<pz_input::ResourceRawInput>().expect("raw");
	assert!(raw.events.is_empty());
	assert!(raw.is_active(PhysicalKey::MouseButtonLeft));
}

#[test]
fn unconsumed_presses_stay_until_gameplay_takes_them() {
	let mut runner = input_runner();
	bind(&runner, |map| {
		input_map_bind_button(map, action(InputAction::Fire), PhysicalKey::MouseButtonLeft)
	});
	push(&runner, left(true, 1000.0));
	run_frame(&mut runner, 1000.0);
	run_frame(&mut runner, 1016.0);
	let mut state = runner.resources.write::<pz_input::ResourceActionState>().expect("state");
	let mut consumer = pz_input::ActionConsumer {
		state: &mut state,
	};
	assert!(consumer.consume_just_pressed(InputAction::Fire, DEVICE_ID_MOUSE));
	assert!(!consumer.consume_just_pressed(InputAction::Fire, DEVICE_ID_MOUSE));
}
