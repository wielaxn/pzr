//! The flush: queued library events become raw input, typed text, window events and the loop's stop flag. No window is opened.

use pz_entities::{App, Runner};
use pz_input::{
	DEVICE_ID_KEYBOARD, DEVICE_ID_MOUSE, InputPlugin, PhysicalKey, ResourceInputClock,
	ResourceRawInput, ResourceTextInput,
};
use pz_platform::{
	InputEvent, InputKind, Key, KeyModifiers, LoopControl, MouseButton, PlatformQueue, QueuedEvent,
	WindowEvent, WindowEvents, WindowPlugin,
};
use pz_stages::FrameStage;
use sdl3::keyboard::Scancode;

fn runner() -> Runner {
	let mut app = App::new(&FrameStage::ALL);
	app.add_plugin(InputPlugin);
	app.add_plugin(WindowPlugin);
	app.finish().expect("the plugins plan")
}

fn queue(
	runner: &Runner,
	kind: InputKind,
) {
	runner.resources.write::<PlatformQueue>().expect("queue").events.push(QueuedEvent {
		sdl_window: None,
		event: InputEvent::for_first_player(kind),
	});
}

fn key(
	scancode: Scancode,
	pressed: bool,
) -> InputKind {
	InputKind::Key {
		key: Key::Other(0),
		scancode: scancode as i32 as u32,
		pressed,
		repeat: false,
		modifiers: KeyModifiers::default(),
	}
}

fn tick_at(
	runner: &mut Runner,
	now_ms: f64,
) {
	runner.resources.write::<ResourceInputClock>().expect("clock").begin_frame(now_ms);
	runner.tick();
}

#[test]
fn a_key_press_reaches_the_action_state_through_the_flush() {
	let mut runner = runner();
	queue(&runner, key(Scancode::W, true));
	tick_at(&mut runner, 2000.0);
	let raw = runner.resources.read::<ResourceRawInput>().expect("raw");
	assert!(raw.is_active(PhysicalKey::KeyW));
	let tracking =
		runner.resources.read::<pz_input::ResourceInputTrackingState>().expect("tracking");
	let event = tracking
		.latest_physical_states
		.get(&pz_input::PhysicalInputTrackerKey {
			physical_input: PhysicalKey::KeyW,
			device_id: DEVICE_ID_KEYBOARD,
		})
		.expect("the key was seen");
	assert_eq!(event.timestamp, 2000.0);
}

#[test]
fn typed_text_is_kept_for_one_frame() {
	let mut runner = runner();
	queue(&runner, InputKind::Text("hi".into()));
	tick_at(&mut runner, 1.0);
	assert_eq!(runner.resources.read::<ResourceTextInput>().expect("text").typed, ["hi"]);
	tick_at(&mut runner, 2.0);
	assert!(runner.resources.read::<ResourceTextInput>().expect("text").typed.is_empty());
}

#[test]
fn a_close_request_stops_the_loop_and_is_reported() {
	let mut runner = runner();
	queue(&runner, InputKind::CloseRequested);
	tick_at(&mut runner, 1.0);
	assert!(runner.resources.read::<LoopControl>().expect("control").stop_requested);
	assert_eq!(
		runner.resources.read::<WindowEvents>().expect("events").events,
		[WindowEvent::CloseRequested {
			window: None
		}]
	);
}

#[test]
fn window_events_last_one_frame_and_keep_their_order() {
	let mut runner = runner();
	queue(&runner, InputKind::Exposed);
	queue(
		&runner,
		InputKind::Resized {
			width: 960,
			height: 540,
		},
	);
	tick_at(&mut runner, 1.0);
	let events = runner.resources.read::<WindowEvents>().expect("events").events.clone();
	assert_eq!(
		events,
		[
			WindowEvent::Exposed {
				window: None
			},
			WindowEvent::Resized {
				window: None,
				width: 960,
				height: 540
			}
		]
	);
	tick_at(&mut runner, 2.0);
	assert!(runner.resources.read::<WindowEvents>().expect("events").events.is_empty());
}

#[test]
fn losing_focus_lets_go_of_held_keys_and_buttons() {
	let mut runner = runner();
	queue(&runner, key(Scancode::D, true));
	queue(
		&runner,
		InputKind::MouseButton {
			button: MouseButton::Left,
			pressed: true,
			x: 1.0,
			y: 2.0,
			clicks: 1,
		},
	);
	tick_at(&mut runner, 1.0);
	queue(&runner, InputKind::FocusLost);
	tick_at(&mut runner, 2.0);
	let raw = runner.resources.read::<ResourceRawInput>().expect("raw");
	assert!(!raw.is_active(PhysicalKey::KeyD));
	assert!(!raw.is_active(PhysicalKey::MouseButtonLeft));
	let mouse = runner.resources.read::<pz_input::ResourceMouseState>().expect("mouse");
	assert!(!mouse.is_down(PhysicalKey::MouseButtonLeft));
	let _ = DEVICE_ID_MOUSE;
}

#[test]
fn the_plugin_builds_without_a_started_window_library() {
	let runner = runner();
	assert!(runner.resources.read::<pz_platform::SdlBackend>().is_none());
}
