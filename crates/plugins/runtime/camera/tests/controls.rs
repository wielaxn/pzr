//! The client's keys, wheel and drag, through the input plugin and the controls plugin (the cases of the view state).

use std::time::Duration;

use pz_camera::ecs::plugin::ClientControlsPlugin;
use pz_camera::ecs::resources::follow::{CharacterFacts, FollowedCharacter};
use pz_camera::ecs::resources::frame::{CameraFrame, CameraMode};
use pz_camera::ecs::resources::surface::ViewSurface;
use pz_camera::logic::actions::{HeldGaitKeys, held_gait_keys};
use pz_camera::logic::camera::{Camera, PAN_PIXELS_PER_SECOND};
use pz_camera::logic::zoom::ZoomLevel;
use pz_camera::types::key_bindings::KeyBindings;
use pz_entities::{App, Runner};
use pz_input::{
	DEVICE_ID_KEYBOARD, DEVICE_ID_MOUSE, InputPlugin, PhysicalKey, RawInputEvent,
	ResourceActionState, ResourceInputClock, ResourceRawInput,
};
use pz_platform::{ClientTicks, LoopControl, WindowPlugin};
use pz_render_shared::projection::{FollowedPosition, world_to_screen_units};
use pz_stages::FrameStage;

const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// The pan follows the real time of a frame, and `ONE_UPDATE` is 0.33 ns longer than 1/60 s: sixty of them pan 0.00001 pixels too far.
const PAN_TIME_ROUNDING_PIXELS: f64 = 1e-4;

fn runner_at(
	x: f64,
	y: f64,
) -> Runner {
	let mut app = App::new(&FrameStage::ALL);
	app.resources.insert(Camera::new(
		FollowedPosition {
			x,
			y,
			level: 0.0,
		},
		ZoomLevel::NORMAL,
	));
	app.add_plugin(InputPlugin);
	app.add_plugin(WindowPlugin);
	app.add_plugin(ClientControlsPlugin::default());
	app.finish().expect("the plugins plan")
}

fn frame(
	runner: &mut Runner,
	now_ms: f64,
	events: Vec<RawInputEvent>,
	updates: u32,
) {
	runner.resources.write::<ResourceRawInput>().expect("raw").events.extend(events);
	runner.resources.write::<ResourceInputClock>().expect("clock").begin_frame(now_ms);
	runner.resources.write::<ClientTicks>().expect("ticks").advance(ONE_UPDATE * updates);
	runner.tick();
}

/// Runs frames with no new events until `updates` updates have run, the most the update clock allows a frame (five).
fn run_updates(
	runner: &mut Runner,
	mut now_ms: f64,
	updates: u32,
) {
	let mut left = updates;
	while left > 0 {
		let this_frame = left.min(5);
		now_ms += 16.0;
		frame(runner, now_ms, vec![], this_frame);
		left -= this_frame;
	}
}

fn key(
	key: PhysicalKey,
	pressed: bool,
	at: f64,
) -> RawInputEvent {
	RawInputEvent::button(key, pressed, at, DEVICE_ID_KEYBOARD)
}

fn mouse_at(
	x: f32,
	y: f32,
	at: f64,
) -> [RawInputEvent; 2] {
	[
		RawInputEvent::analog(PhysicalKey::MousePositionX, x, at, DEVICE_ID_MOUSE),
		RawInputEvent::analog(PhysicalKey::MousePositionY, y, at, DEVICE_ID_MOUSE),
	]
}

fn wheel(
	vertical: f32,
	at: f64,
) -> RawInputEvent {
	RawInputEvent::analog(PhysicalKey::MouseWheelY, vertical, at, DEVICE_ID_MOUSE)
}

fn camera(runner: &Runner) -> (FollowedPosition, f64) {
	let camera = runner.resources.read::<Camera>().expect("camera");
	(camera.position(), camera.zoom_factor())
}

fn screen(position: FollowedPosition) -> (f64, f64) {
	world_to_screen_units(position.x, position.y, position.level)
}

#[test]
fn a_held_pan_key_moves_the_camera_by_the_speed_for_the_time_that_passed() {
	let mut runner = runner_at(100.0, 100.0);
	let before = screen(camera(&runner).0);
	frame(&mut runner, 1000.0, vec![key(PhysicalKey::KeyW, true, 1000.0)], 1);
	run_updates(&mut runner, 1000.0, 59);
	let after = screen(camera(&runner).0);
	assert!((after.0 - before.0).abs() < 1e-6);
	assert!((before.1 - after.1 - PAN_PIXELS_PER_SECOND).abs() < PAN_TIME_ROUNDING_PIXELS);
}

#[test]
fn the_arrow_keys_pan_like_the_letters_and_two_keys_move_diagonally() {
	let mut runner = runner_at(0.0, 0.0);
	frame(
		&mut runner,
		1000.0,
		vec![key(PhysicalKey::KeyArrowUp, true, 1000.0), key(PhysicalKey::KeyD, true, 1000.0)],
		0,
	);
	run_updates(&mut runner, 1000.0, 60);
	let (sx, sy) = screen(camera(&runner).0);
	assert!((sx.hypot(sy) - PAN_PIXELS_PER_SECOND).abs() < PAN_TIME_ROUNDING_PIXELS);
}

#[test]
fn opposite_keys_cancel_and_releasing_stops_the_pan() {
	let mut runner = runner_at(5.0, 5.0);
	frame(
		&mut runner,
		1000.0,
		vec![key(PhysicalKey::KeyA, true, 1000.0), key(PhysicalKey::KeyD, true, 1000.0)],
		10,
	);
	assert_eq!((camera(&runner).0.x, camera(&runner).0.y), (5.0, 5.0));
	frame(&mut runner, 1016.0, vec![key(PhysicalKey::KeyA, false, 1016.0)], 10);
	let moved = camera(&runner).0.x;
	frame(&mut runner, 1032.0, vec![key(PhysicalKey::KeyD, false, 1032.0)], 10);
	assert_eq!(camera(&runner).0.x, moved);
}

#[test]
fn a_held_key_does_not_pan_in_a_frame_with_no_update() {
	let mut runner = runner_at(5.0, 5.0);
	frame(&mut runner, 1000.0, vec![key(PhysicalKey::KeyS, true, 1000.0)], 0);
	assert_eq!((camera(&runner).0.x, camera(&runner).0.y), (5.0, 5.0));
}

#[test]
fn the_wheel_zooms_in_away_from_the_user_and_out_toward_the_user_one_step_per_event() {
	let mut runner = runner_at(0.0, 0.0);
	frame(&mut runner, 1000.0, vec![wheel(1.0, 1000.0)], 0);
	assert_eq!(camera(&runner).1, 0.75);
	frame(&mut runner, 1016.0, vec![wheel(-1.0, 1016.0), wheel(-1.0, 1016.0)], 0);
	assert_eq!(camera(&runner).1, 1.25);
}

#[test]
fn equals_and_minus_step_the_zoom() {
	let mut runner = runner_at(0.0, 0.0);
	frame(&mut runner, 1000.0, vec![key(PhysicalKey::KeyMinus, true, 1000.0)], 0);
	assert_eq!(camera(&runner).1, 1.25);
	frame(&mut runner, 1016.0, vec![key(PhysicalKey::KeyMinus, false, 1016.0)], 0);
	frame(&mut runner, 1032.0, vec![key(PhysicalKey::KeyEqual, true, 1032.0)], 0);
	assert_eq!(camera(&runner).1, 1.0);
}

#[test]
fn dragging_with_the_left_button_moves_the_world_with_the_mouse() {
	let mut runner = runner_at(50.0, 50.0);
	let before = screen(camera(&runner).0);
	let mut events = mouse_at(100.0, 100.0, 1000.0).to_vec();
	events.push(RawInputEvent::button(PhysicalKey::MouseButtonLeft, true, 1000.0, DEVICE_ID_MOUSE));
	frame(&mut runner, 1000.0, events, 0);
	frame(&mut runner, 1016.0, mouse_at(130.0, 90.0, 1016.0).to_vec(), 0);
	let after = screen(camera(&runner).0);
	assert!((before.0 - after.0 - 30.0).abs() < 1e-6, "dragged right, the camera went left");
	assert!((before.1 - after.1 + 10.0).abs() < 1e-6, "dragged up, the camera went down");
}

#[test]
fn moving_the_mouse_without_a_drag_or_after_release_does_nothing() {
	let mut runner = runner_at(50.0, 50.0);
	frame(&mut runner, 1000.0, mouse_at(10.0, 10.0, 1000.0).to_vec(), 0);
	assert_eq!((camera(&runner).0.x, camera(&runner).0.y), (50.0, 50.0));
	let press = RawInputEvent::button(PhysicalKey::MouseButtonLeft, true, 1016.0, DEVICE_ID_MOUSE);
	let release =
		RawInputEvent::button(PhysicalKey::MouseButtonLeft, false, 1032.0, DEVICE_ID_MOUSE);
	frame(&mut runner, 1016.0, vec![press], 0);
	frame(&mut runner, 1032.0, vec![release], 0);
	frame(&mut runner, 1048.0, mouse_at(80.0, 80.0, 1048.0).to_vec(), 0);
	assert_eq!((camera(&runner).0.x, camera(&runner).0.y), (50.0, 50.0));
}

#[test]
fn reset_returns_to_the_start_position_and_zoom() {
	let mut runner = runner_at(7.0, 8.0);
	frame(&mut runner, 1000.0, vec![key(PhysicalKey::KeyD, true, 1000.0)], 0);
	run_updates(&mut runner, 1000.0, 20);
	frame(&mut runner, 1016.0, vec![wheel(-1.0, 1016.0)], 0);
	frame(&mut runner, 1032.0, vec![key(PhysicalKey::KeyR, true, 1032.0)], 0);
	let (position, zoom) = camera(&runner);
	assert_eq!((position.x, position.y, zoom), (7.0, 8.0, 1.0));
}

#[test]
fn escape_stops_the_loop() {
	let mut runner = runner_at(0.0, 0.0);
	frame(&mut runner, 1000.0, vec![key(PhysicalKey::KeyEscape, true, 1000.0)], 0);
	assert!(runner.resources.read::<LoopControl>().expect("control").stop_requested);
}

/// Tells the camera whom to follow, as the window's follow system does each frame.
fn follow(
	runner: &Runner,
	player: FollowedPosition,
) {
	*runner.resources.write::<FollowedCharacter>().expect("follow slot") =
		FollowedCharacter(Some(CharacterFacts::standing_at(player)));
	runner.resources.write::<ViewSurface>().expect("surface").0 = Some((1280, 720));
}

fn published_centre(runner: &Runner) -> FollowedPosition {
	runner.resources.read::<CameraFrame>().expect("frame").view_centre
}

/// The place the camera showed on each frame of a walk: the keys are held, a player walks at a steady speed, and each frame runs the
/// pass (keys, then the picture is made from the camera) and then gives the camera the player's place, as the frame loop does.
/// `updates` is how many of the 60 per second updates each frame owed.
fn camera_shown_while_following(
	updates: &[u32],
	frames: usize,
) -> Vec<(f64, f64)> {
	const SQUARES_PER_FRAME: f64 = 0.0267;
	let mut runner = runner_at(100.0, 100.0);
	frame(&mut runner, 1000.0, vec![key(PhysicalKey::KeyD, true, 1000.0)], 1);
	let mut shown = Vec::new();
	for index in 0..frames {
		let now = 1016.0 + 16.7 * index as f64;
		frame(&mut runner, now, vec![], updates[index % updates.len()]);
		let at = published_centre(&runner);
		shown.push((at.x, at.y));
		let walked = SQUARES_PER_FRAME * (index + 1) as f64;
		follow(
			&runner,
			FollowedPosition {
				x: 100.0 + walked,
				y: 100.0 - walked,
				level: 0.0,
			},
		);
	}
	shown
}

fn spread_of_steps(places: &[(f64, f64)]) -> (f64, f64) {
	let steps: Vec<f64> = places
		.windows(2)
		.map(|pair| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1))
		.collect();
	let mean = steps.iter().sum::<f64>() / steps.len() as f64;
	let variance = steps.iter().map(|step| (step - mean).powi(2)).sum::<f64>() / steps.len() as f64;
	(mean, variance.sqrt())
}

/// The camera of a followed player moves the same step on every frame, even when the frames owe 0, 1 or 2 updates: the walk keys must
/// not pan it. (A pan of 10 pixels an update on top of the followed place made the picture jump back and forth.)
#[test]
fn a_followed_camera_moves_evenly_whatever_the_updates_each_frame_owes() {
	let shown = camera_shown_while_following(&[1, 1, 0, 2, 1, 1, 1, 0, 2, 1], 120);
	let (mean, deviation) = spread_of_steps(&shown[2..]);
	assert!(mean > 0.0, "the camera follows the player");
	assert!(deviation / mean < 1e-6, "step {mean} varies by {deviation}");
}

/// While a character is played the viewer camera's keys, drag and wheel do not move anything: the stock camera follows the character.
#[test]
fn the_viewer_controls_do_nothing_while_a_character_is_followed() {
	let mut runner = runner_at(100.0, 100.0);
	let player = FollowedPosition {
		x: 101.0,
		y: 99.0,
		level: 0.0,
	};
	follow(&runner, player);
	let viewer_before = camera(&runner);
	frame(&mut runner, 1000.0, vec![key(PhysicalKey::KeyW, true, 1000.0)], 1);
	run_updates(&mut runner, 1000.0, 30);
	assert_eq!(camera(&runner), viewer_before, "the viewer camera stayed where it was");
	frame(&mut runner, 2000.0, vec![wheel(-1.0, 2000.0)], 1);
	let frame_state = *runner.resources.read::<CameraFrame>().expect("frame");
	assert_eq!(frame_state.mode, CameraMode::Stock);
	assert_eq!(frame_state.view_centre.x, 101.0);
	assert_eq!(frame_state.view_centre.y, 99.0);
}

/// The free camera is not part of the simulation: it moves by the real time of each frame, also by a frame that owes no update.
#[test]
fn a_frame_too_short_for_an_update_still_pans_the_camera() {
	let mut runner = runner_at(100.0, 100.0);
	frame(&mut runner, 1000.0, vec![key(PhysicalKey::KeyW, true, 1000.0)], 0);
	let before = screen(camera(&runner).0);
	runner.resources.write::<ClientTicks>().expect("ticks").advance(Duration::from_millis(5));
	runner.tick();
	let after = screen(camera(&runner).0);
	assert!((before.1 - after.1 - PAN_PIXELS_PER_SECOND * 0.005).abs() < PAN_TIME_ROUNDING_PIXELS);
}

fn runner_with_keys(rebound: &[(&str, &[&str])]) -> Runner {
	let mut names = pz_settings::KeyNames::new();
	for (action, keys) in rebound {
		names.insert((*action).to_owned(), keys.iter().map(|key| (*key).to_owned()).collect());
	}
	runner_with_bindings(KeyBindings::with_rebound(&names).expect("keys"))
}

fn runner_with_stock_file(text: &str) -> Runner {
	let file = pz_options::StockKeyBindings::from_file_text(None, Some(text));
	runner_with_bindings(
		KeyBindings::from_sources(&file, &pz_settings::KeyNames::new()).expect("keys"),
	)
}

fn runner_with_bindings(keys: KeyBindings) -> Runner {
	let mut app = App::new(&FrameStage::ALL);
	app.resources.insert(Camera::new(
		FollowedPosition {
			x: 0.0,
			y: 0.0,
			level: 0.0,
		},
		ZoomLevel::NORMAL,
	));
	app.add_plugin(InputPlugin);
	app.add_plugin(WindowPlugin);
	app.add_plugin(ClientControlsPlugin::default().with_key_bindings(keys));
	app.finish().expect("the plugins plan")
}

fn gait_keys(runner: &Runner) -> HeldGaitKeys {
	held_gait_keys(&runner.resources.read::<ResourceActionState>().expect("the action state"))
}

/// The settings' key names reach the input map: the rebound key drives the action, the key it replaced no longer does.
#[test]
fn a_rebound_key_drives_its_action_and_the_old_key_does_not() {
	let mut runner = runner_with_keys(&[("crouch", &["X"]), ("run", &["Space"])]);
	frame(&mut runner, 10.0, vec![key(PhysicalKey::KeyX, true, 10.0)], 1);
	assert!(gait_keys(&runner).sneak && gait_keys(&runner).sneak_pressed);
	frame(&mut runner, 30.0, vec![key(PhysicalKey::KeyX, false, 30.0)], 1);
	frame(&mut runner, 50.0, vec![key(PhysicalKey::KeyC, true, 50.0)], 1);
	assert!(!gait_keys(&runner).sneak, "C is unbound now");
	frame(&mut runner, 70.0, vec![key(PhysicalKey::KeyC, false, 70.0)], 1);
	frame(&mut runner, 90.0, vec![key(PhysicalKey::KeySpace, true, 90.0)], 1);
	assert!(gait_keys(&runner).run, "the run key was moved to space");
	frame(&mut runner, 110.0, vec![key(PhysicalKey::KeySpace, false, 110.0)], 1);
	frame(&mut runner, 130.0, vec![key(PhysicalKey::KeyShiftLeft, true, 130.0)], 1);
	assert!(!gait_keys(&runner).run, "left shift no longer runs");
}

/// A key pressed and let go inside one frame is up at the update but was pressed: the toggles count it.
#[test]
fn a_tap_shorter_than_a_frame_is_a_press_though_the_key_is_up() {
	let mut runner = runner_with_keys(&[]);
	let tap =
		vec![key(PhysicalKey::KeyAltLeft, true, 10.0), key(PhysicalKey::KeyAltLeft, false, 12.0)];
	frame(&mut runner, 12.0, tap, 1);
	let keys = gait_keys(&runner);
	assert!(keys.sprint_pressed && !keys.sprint);
}

/// A stock binding with control held is a chord: the key with either control triggers it; the key alone and control alone do not.
#[test]
fn a_stock_binding_with_a_modifier_needs_the_modifier_and_the_key() {
	let mut runner = runner_with_stock_file("VERSION=2\nCrouch=key:45;ctrl:true\n");
	frame(&mut runner, 10.0, vec![key(PhysicalKey::KeyX, true, 10.0)], 1);
	assert!(!gait_keys(&runner).sneak, "the key alone does nothing");
	frame(&mut runner, 30.0, vec![key(PhysicalKey::KeyX, false, 30.0)], 1);
	frame(&mut runner, 50.0, vec![key(PhysicalKey::KeyControlLeft, true, 50.0)], 1);
	assert!(!gait_keys(&runner).sneak, "the modifier alone does nothing");
	frame(&mut runner, 70.0, vec![key(PhysicalKey::KeyX, true, 70.0)], 1);
	assert!(gait_keys(&runner).sneak && gait_keys(&runner).sneak_pressed);
	frame(&mut runner, 90.0, vec![key(PhysicalKey::KeyX, false, 90.0)], 1);
	assert!(!gait_keys(&runner).sneak);
	frame(&mut runner, 110.0, vec![key(PhysicalKey::KeyControlLeft, false, 110.0)], 1);
	frame(&mut runner, 130.0, vec![key(PhysicalKey::KeyControlRight, true, 130.0)], 1);
	frame(&mut runner, 150.0, vec![key(PhysicalKey::KeyX, true, 150.0)], 1);
	assert!(gait_keys(&runner).sneak, "the right control meets the modifier too");
}

/// The default key of the action no longer stands in for a binding with a modifier.
#[test]
fn the_default_key_does_not_drive_an_action_whose_binding_needs_a_modifier() {
	let mut runner = runner_with_stock_file("VERSION=2\nCrouch=key:45;ctrl:true\n");
	frame(&mut runner, 10.0, vec![key(PhysicalKey::KeyC, true, 10.0)], 1);
	assert!(!gait_keys(&runner).sneak);
}

/// Shift with a key that needs shift still runs (the modifier keeps its own action), and the plain keys of other actions are unaffected.
#[test]
fn the_modifier_keeps_its_own_action_and_other_plain_keys_still_work() {
	let mut runner = runner_with_stock_file("VERSION=2\nCrouch=key:45;shift:true\n");
	frame(&mut runner, 10.0, vec![key(PhysicalKey::KeyShiftLeft, true, 10.0)], 1);
	frame(&mut runner, 30.0, vec![key(PhysicalKey::KeyX, true, 30.0)], 1);
	let keys = gait_keys(&runner);
	assert!(keys.sneak, "shift and the key");
	assert!(keys.run, "shift still runs");
	frame(&mut runner, 50.0, vec![key(PhysicalKey::KeyW, true, 50.0)], 1);
	let before = screen(camera(&runner).0);
	run_updates(&mut runner, 50.0, 30);
	assert!(screen(camera(&runner).0).1 < before.1, "W still pans while shift is held");
}

/// A pan key that needs shift pans only with shift held.
#[test]
fn a_pan_key_that_needs_a_modifier_pans_only_with_it() {
	let mut runner = runner_with_stock_file("VERSION=2\nForward=key:17;shift:true\n");
	let start = screen(camera(&runner).0);
	frame(&mut runner, 1000.0, vec![key(PhysicalKey::KeyW, true, 1000.0)], 1);
	run_updates(&mut runner, 1000.0, 30);
	assert_eq!(screen(camera(&runner).0), start, "W alone does not pan");
	frame(&mut runner, 2000.0, vec![key(PhysicalKey::KeyShiftRight, true, 2000.0)], 1);
	run_updates(&mut runner, 2000.0, 30);
	assert!(screen(camera(&runner).0).1 < start.1, "shift and W pan the view up the screen");
}
