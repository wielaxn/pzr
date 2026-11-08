//! The binding functions (el's `input_core/mapping` cases: basic binding, chord binding, axis pairs).

use pz_entities::App;
use pz_input::logic::api::InputBindings;
use pz_input::logic::input_map::*;
use pz_input::{
	Action, AxisPairBindOptions, DEVICE_ID_KEYBOARD, PhysicalKey, ResourceActionState,
	ResourceInputMap, action_enum,
};

#[derive(Clone, Copy)]
enum GameAction {
	Jump = 0,
	Shoot,
	CameraPan,
}
action_enum!(GameAction);

#[derive(Clone, Copy)]
enum OtherAction {
	Jump = 0,
}
action_enum!(OtherAction);

#[derive(Clone, Copy)]
enum RunAction {
	Run,
	SingleChordFallback,
}
action_enum!(RunAction);

#[derive(Clone, Copy)]
enum MoveAction {
	Movement,
}
action_enum!(MoveAction);

#[test]
fn a_simple_button_action_is_bound_and_found_by_enum_value() {
	let mut map = ResourceInputMap::default();
	input_map_bind_button(&mut map, Action::of(GameAction::Jump), PhysicalKey::KeySpace);
	assert_eq!(
		input_map_get_button_action(&map, PhysicalKey::KeySpace),
		Some(Action::of(GameAction::Jump))
	);
}

#[test]
fn a_simple_axis_action_is_bound_and_found_by_enum_value() {
	let mut map = ResourceInputMap::default();
	input_map_bind_axis_single(
		&mut map,
		Action::of(GameAction::CameraPan),
		PhysicalKey::GamepadLeftStickX,
	);
	assert_eq!(
		input_map_get_axis_action(&map, PhysicalKey::GamepadLeftStickX),
		Some(Action::of(GameAction::CameraPan))
	);
}

#[test]
fn enums_work_through_the_binding_views_and_nothing_is_pressed_yet() {
	let mut map = ResourceInputMap::default();
	InputBindings {
		input_map: &mut map,
	}
	.bind_button(GameAction::Jump, PhysicalKey::KeySpace);
	let state = ResourceActionState::default();
	let query = pz_input::ActionQuery {
		state: &state,
	};
	assert!(!query.is_pressed(GameAction::Jump, DEVICE_ID_KEYBOARD));
	assert_eq!(
		input_map_get_button_action(&map, PhysicalKey::KeySpace),
		Some(Action::of(GameAction::Jump))
	);
}

#[test]
fn enums_with_equal_numbers_do_not_collide() {
	let mut map = ResourceInputMap::default();
	input_map_bind_button(&mut map, Action::of(GameAction::Jump), PhysicalKey::KeySpace);
	input_map_bind_button(&mut map, Action::of(OtherAction::Jump), PhysicalKey::KeyW);
	let space = input_map_get_button_action(&map, PhysicalKey::KeySpace).expect("bound");
	let w = input_map_get_button_action(&map, PhysicalKey::KeyW).expect("bound");
	assert_eq!(space, Action::of(GameAction::Jump));
	assert_eq!(w, Action::of(OtherAction::Jump));
	assert_ne!(space, w);
	assert_ne!(Action::of(GameAction::Shoot), Action::of(GameAction::Jump));
}

#[test]
fn a_chord_has_the_same_key_in_any_order() {
	let one = vec![PhysicalKey::KeyControlLeft, PhysicalKey::KeyC];
	let other = vec![PhysicalKey::KeyC, PhysicalKey::KeyControlLeft];
	assert_eq!(input_map_get_chord_key(&one), input_map_get_chord_key(&other));
}

#[test]
fn a_chord_is_bound_and_its_keys_are_noted() {
	let mut map = ResourceInputMap::default();
	let chord = vec![PhysicalKey::KeyShiftLeft, PhysicalKey::KeyW];
	input_map_bind_chord(&mut map, Action::of(RunAction::Run), &chord);
	assert_eq!(input_map_get_chord_action(&map, &chord), Some(Action::of(RunAction::Run)));
	assert!(input_map_is_key_in_chord(&map, PhysicalKey::KeyShiftLeft));
	assert!(input_map_is_key_in_chord(&map, PhysicalKey::KeyW));
}

#[test]
fn a_chord_of_one_key_is_a_button_binding() {
	let mut map = ResourceInputMap::default();
	input_map_bind_chord(
		&mut map,
		Action::of(RunAction::SingleChordFallback),
		&vec![PhysicalKey::KeySpace],
	);
	assert_eq!(
		input_map_get_button_action(&map, PhysicalKey::KeySpace),
		Some(Action::of(RunAction::SingleChordFallback))
	);
	assert!(map.chord_action_map.is_empty());
}

#[test]
fn composite_directional_keys_are_bound_to_one_action() {
	let mut map = ResourceInputMap::default();
	input_map_bind_axis_pair(
		&mut map,
		Action::of(MoveAction::Movement),
		&AxisPairBindOptions {
			digital_up: Some(PhysicalKey::KeyW),
			digital_down: Some(PhysicalKey::KeyS),
			digital_left: Some(PhysicalKey::KeyA),
			digital_right: Some(PhysicalKey::KeyD),
			..AxisPairBindOptions::default()
		},
	);
	let binding =
		input_map_get_axis_pair_inputs(&map, Action::of(MoveAction::Movement)).expect("bound");
	assert_eq!(binding.up, Some(PhysicalKey::KeyW));
	assert!(input_map_get_button_action(&map, PhysicalKey::KeyS).is_some());
}

#[test]
fn the_plugin_gives_an_app_empty_bindings() {
	let mut app = App::new(&pz_stages::FrameStage::ALL);
	app.add_plugin(pz_input::InputPlugin);
	let runner = app.finish().expect("plans");
	let map = runner.resources.read::<ResourceInputMap>().expect("map");
	assert!(map.single_action_map.is_empty());
}
