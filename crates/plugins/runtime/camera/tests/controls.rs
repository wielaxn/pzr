//! The client's keys, wheel and drag, through the input plugin and the controls plugin (the cases of the view state).

use std::time::Duration;

use pz_camera::ecs::plugin::ClientControlsPlugin;
use pz_camera::logic::camera::{Camera, PAN_PIXELS_PER_SECOND};
use pz_camera::logic::zoom::ZoomLevel;
use pz_entities::{App, Runner};
use pz_input::{
	DEVICE_ID_KEYBOARD, DEVICE_ID_MOUSE, InputPlugin, PhysicalKey, RawInputEvent,
	ResourceInputClock, ResourceRawInput,
};
use pz_platform::{ClientTicks, LoopControl, WindowPlugin};
use pz_render_shared::projection::{FollowedPosition, world_to_screen_units};
use pz_stages::FrameStage;

const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);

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
	app.add_plugin(ClientControlsPlugin);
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
fn a_held_pan_key_moves_the_camera_by_the_speed_for_the_updates_that_ran() {
	let mut runner = runner_at(100.0, 100.0);
	let before = screen(camera(&runner).0);
	frame(&mut runner, 1000.0, vec![key(PhysicalKey::KeyW, true, 1000.0)], 1);
	run_updates(&mut runner, 1000.0, 59);
	let after = screen(camera(&runner).0);
	assert!((after.0 - before.0).abs() < 1e-6);
	assert!((before.1 - after.1 - PAN_PIXELS_PER_SECOND).abs() < 1e-6);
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
	assert!((sx.hypot(sy) - PAN_PIXELS_PER_SECOND).abs() < 1e-6);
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
fn plus_and_minus_step_the_zoom() {
	let mut runner = runner_at(0.0, 0.0);
	frame(&mut runner, 1000.0, vec![key(PhysicalKey::KeyMinus, true, 1000.0)], 0);
	assert_eq!(camera(&runner).1, 1.25);
	frame(&mut runner, 1016.0, vec![key(PhysicalKey::KeyMinus, false, 1016.0)], 0);
	frame(&mut runner, 1032.0, vec![key(PhysicalKey::KeyNumpadAdd, true, 1032.0)], 0);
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
