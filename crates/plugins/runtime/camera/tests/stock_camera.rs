//! The stock camera through the scheduler with invented inputs (no oracle needed): the keys, the right mouse button, pause, the lag a
//! script sees at the update event, and what the frame state holds for the renderer and the Lua API.

use std::time::Duration;

use pz_camera::ecs::plugin::ClientControlsPlugin;
use pz_camera::ecs::resources::aim_input::AimInput;
use pz_camera::ecs::resources::follow::{CameraWorld, CharacterFacts, FollowedCharacter};
use pz_camera::ecs::resources::frame::{CameraFrame, CameraMode};
use pz_camera::ecs::resources::options::CameraOptions;
use pz_camera::ecs::resources::surface::ViewSurface;
use pz_camera::logic::camera::Camera;
use pz_camera::logic::pan_target::aim_pan_target;
use pz_camera::logic::rules::CameraRules;
use pz_camera::logic::view_geometry::Viewport;
use pz_camera::logic::zoom::ZoomLevel;
use pz_camera::types::client_action::ClientAction;
use pz_entities::{App, Runner};
use pz_input::logic::input_map::input_map_bind_button;
use pz_input::{
	DEVICE_ID_KEYBOARD, DEVICE_ID_MOUSE, InputPlugin, IntoAction, PhysicalKey, RawInputEvent,
	ResourceInputClock, ResourceInputMap, ResourceRawInput,
};
use pz_platform::{ClientTicks, WindowPlugin};
use pz_render_shared::projection::FollowedPosition;
use pz_stages::FrameStage;

const FRAME: Duration = Duration::from_nanos(16_666_667);

fn played_at(
	x: f64,
	y: f64,
) -> CharacterFacts {
	CharacterFacts::standing_at(FollowedPosition {
		x,
		y,
		level: 0.0,
	})
}

fn runner_with(
	rules: CameraRules,
	options: CameraOptions,
) -> Runner {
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
	app.add_plugin(ClientControlsPlugin::new(rules, options));
	let runner = app.finish().expect("the plugins plan");
	runner.resources.write::<ViewSurface>().expect("surface").0 = Some((1280, 720));
	runner
}

fn runner() -> Runner {
	runner_with(CameraRules::FAITHFUL, CameraOptions::default())
}

fn frame(
	runner: &mut Runner,
	now_ms: f64,
	character: CharacterFacts,
	events: Vec<RawInputEvent>,
) -> CameraFrame {
	*runner.resources.write::<FollowedCharacter>().expect("follow") =
		FollowedCharacter(Some(character));
	runner.resources.write::<ResourceRawInput>().expect("raw").events.extend(events);
	runner.resources.write::<ResourceInputClock>().expect("clock").begin_frame(now_ms);
	runner.resources.write::<ClientTicks>().expect("ticks").advance(FRAME);
	runner.tick();
	*runner.resources.read::<CameraFrame>().expect("frame")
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

fn settle(
	runner: &mut Runner,
	from_ms: f64,
	frames: u32,
	character: CharacterFacts,
) -> CameraFrame {
	let mut last = *runner.resources.read::<CameraFrame>().expect("frame");
	for index in 1..=frames {
		last = frame(runner, from_ms + f64::from(index) * 16.667, character, vec![]);
	}
	last
}

/// Z7b: `=` zooms in and `-` out one level on the press, and holding repeats nothing.
#[test]
fn the_zoom_keys_step_the_target_on_the_press_edge_only() {
	let mut runner = runner();
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, vec![]);
	let pressed = frame(&mut runner, 1017.0, me, vec![key(PhysicalKey::KeyEqual, true, 1017.0)]);
	assert_eq!(pressed.target_level, 0.75);
	let held = settle(&mut runner, 1017.0, 30, me);
	assert_eq!(held.target_level, 0.75, "a held key does not repeat");
	let out = frame(&mut runner, 1600.0, me, vec![key(PhysicalKey::KeyMinus, true, 1600.0)]);
	assert_eq!(out.target_level, 1.0);
}

/// The stock has no numpad zoom (Z7e).
#[test]
fn the_numpad_does_not_zoom() {
	let mut runner = runner();
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, vec![]);
	let state = frame(&mut runner, 1017.0, me, vec![key(PhysicalKey::KeyNumpadAdd, true, 1017.0)]);
	assert_eq!(state.target_level, 1.0);
}

/// Z7b: a press while the game is paused does nothing, the pan key still works (P4).
#[test]
fn a_paused_game_ignores_the_zoom_keys() {
	let mut runner = runner();
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, vec![]);
	runner.resources.write::<CameraWorld>().expect("world").game_paused = true;
	let state = frame(&mut runner, 1017.0, me, vec![key(PhysicalKey::KeyEqual, true, 1017.0)]);
	assert_eq!(state.target_level, 1.0);
}

/// Z7b, the stock's probe `CL_cleanup` (2026-11-15): the wheel zooms while the game is paused, with the Escape menu open as with none; only the zoom keys stand
/// still. Two notches up at the stock's resting zoom give the level 0.5, here the two levels below 1.
#[test]
fn a_paused_game_still_zooms_with_the_wheel() {
	let mut runner = runner();
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, vec![]);
	runner.resources.write::<CameraWorld>().expect("world").game_paused = true;
	let notch = |at: f64| RawInputEvent::analog(PhysicalKey::MouseWheelY, 1.0, at, DEVICE_ID_MOUSE);
	let first = frame(&mut runner, 1017.0, me, vec![notch(1017.0)]);
	assert_eq!(first.target_level, 0.75);
	let second = frame(&mut runner, 1100.0, me, vec![notch(1100.0)]);
	assert_eq!(second.target_level, 0.5);
}

/// P3, P9: the right mouse button is an aim input, and the pan slides toward the mouse at the edge of the window.
#[test]
fn the_right_mouse_button_aims_and_pans_toward_the_mouse() {
	let mut runner = runner();
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, vec![]);
	let mut events = mouse_at(1240.0, 359.0, 1017.0).to_vec();
	events.push(RawInputEvent::button(
		PhysicalKey::MouseButtonRight,
		true,
		1017.0,
		DEVICE_ID_MOUSE,
	));
	frame(&mut runner, 1017.0, me, events);
	let panned = settle(&mut runner, 1017.0, 120, me);
	assert!(panned.pan.0 > 500, "pan {:?}", panned.pan);
	assert!(panned.changing);
}

fn press_right_button(at: f64) -> RawInputEvent {
	RawInputEvent::button(PhysicalKey::MouseButtonRight, true, at, DEVICE_ID_MOUSE)
}

fn release_right_button(at: f64) -> RawInputEvent {
	RawInputEvent::button(PhysicalKey::MouseButtonRight, false, at, DEVICE_ID_MOUSE)
}

fn aim_input(runner: &Runner) -> AimInput {
	*runner.resources.read::<AimInput>().expect("aim input")
}

/// Frames of `FRAME` after the one that pressed the right button: how many pass before the aim input counts, with the pointer at the
/// window's east edge, up to `limit`.
fn frames_until_the_button_aims(
	runner: &mut Runner,
	me: CharacterFacts,
	limit: u32,
) -> Option<u32> {
	(1..=limit).find(|index| {
		frame(runner, 1017.0 + f64::from(*index) * 16.667, me, vec![]);
		aim_input(runner).held
	})
}

/// P3a, AIM-A1: the right button aims only after 0.15 s down, then the pan follows one frame later.
#[test]
fn the_right_button_aims_after_a_hold_of_a_hundred_and_fifty_milliseconds_and_the_pan_one_frame_later()
 {
	let mut runner = runner();
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, mouse_at(1240.0, 360.0, 1000.0).to_vec());
	let on_press = frame(&mut runner, 1017.0, me, vec![press_right_button(1017.0)]);
	assert!(!aim_input(&runner).held, "the frame of the press does not aim");
	assert_eq!(on_press.pan, (0, 0));
	let waited = frames_until_the_button_aims(&mut runner, me, 30).expect("it aims in the end");
	let seconds = waited as f32 * 0.016667;
	assert!((0.14..0.17).contains(&seconds), "aims after {seconds} s, {waited} frames");
	let unpanned = *runner.resources.read::<CameraFrame>().expect("frame");
	assert_eq!(unpanned.pan, (0, 0), "the pan reads the flag of the frame before");
	let first_pan = frame(&mut runner, 1017.0 + f64::from(waited + 1) * 16.667, me, vec![]);
	assert!(first_pan.pan.0 > 0, "the frame after it does pan");
}

/// P3a: a click or a short hold never aims, never pans and never gives the player an aim input.
#[test]
fn a_right_button_held_for_a_tenth_of_a_second_never_aims_or_pans() {
	let mut runner = runner();
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, mouse_at(1240.0, 360.0, 1000.0).to_vec());
	frame(&mut runner, 1017.0, me, vec![press_right_button(1017.0)]);
	for index in 1..6 {
		let state = frame(&mut runner, 1017.0 + f64::from(index) * 16.667, me, vec![]);
		assert!(!aim_input(&runner).held, "frame {index}");
		assert_eq!(state.pan, (0, 0), "frame {index}");
	}
	frame(&mut runner, 1130.0, me, vec![release_right_button(1130.0)]);
	let after = settle(&mut runner, 1130.0, 40, me);
	assert_eq!(after.pan, (0, 0));
	assert!(!aim_input(&runner).held);
}

/// P3a: the release forgets the count, so a second press waits its own 0.15 s.
#[test]
fn a_second_press_waits_for_its_own_delay() {
	let mut runner = runner();
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, mouse_at(1240.0, 360.0, 1000.0).to_vec());
	frame(&mut runner, 1017.0, me, vec![press_right_button(1017.0)]);
	frames_until_the_button_aims(&mut runner, me, 30).expect("aims");
	frame(&mut runner, 1400.0, me, vec![release_right_button(1400.0)]);
	assert!(!aim_input(&runner).held, "the release ends the aim input in its frame");
	frame(&mut runner, 1417.0, me, vec![press_right_button(1417.0)]);
	assert!(!aim_input(&runner).held, "the new press has not counted yet");
}

/// AIM-A1: the aim key counts at once, and the player and the pan read the same flag.
#[test]
fn the_aim_key_counts_at_once() {
	let mut runner = runner();
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, mouse_at(1240.0, 360.0, 1000.0).to_vec());
	frame(&mut runner, 1017.0, me, vec![key(PhysicalKey::KeyControlLeft, true, 1017.0)]);
	assert!(aim_input(&runner).held, "the frame of the press aims");
	let panned = frame(&mut runner, 1034.0, me, vec![]);
	assert!(panned.pan.0 > 0, "and the pan follows one frame later");
}

/// AIM-C1: the pan key pans and is not an aim input.
#[test]
fn the_pan_key_is_not_an_aim_input() {
	let mut runner = runner();
	let mut map = runner.resources.write::<ResourceInputMap>().expect("map");
	input_map_bind_button(&mut map, ClientAction::PanCamera.into_action(), PhysicalKey::KeyP);
	drop(map);
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, mouse_at(1240.0, 360.0, 1000.0).to_vec());
	let pressed = frame(&mut runner, 1017.0, me, vec![key(PhysicalKey::KeyP, true, 1017.0)]);
	assert!(!aim_input(&runner).held);
	let held = settle(&mut runner, 1017.0, 30, me);
	assert!(!aim_input(&runner).held, "held for half a second");
	assert!(held.pan.0 > pressed.pan.0, "the pan key pans: {:?}", held.pan);
}

/// P10: every reader gets the pair the game reads: the row one up, whole pixels, cut to the window.
#[test]
fn the_aim_input_carries_the_pointer_pair_the_game_reads() {
	let mut runner = runner();
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, mouse_at(1240.4, 360.8, 1000.0).to_vec());
	assert_eq!(aim_input(&runner).mouse, (1240.0, 359.0));
	frame(&mut runner, 1017.0, me, mouse_at(2000.0, 100.0, 1017.0).to_vec());
	assert_eq!(aim_input(&runner).mouse, (1279.0, 99.0), "a pointer outside reads as the edge");
}

/// P3 with P10, measured: the aim pan target of the pointer `(1240, 360)` is `(1294.9, -3.8)`, and the pointer dragged out of the window
/// at the same row gives the target of the edge point.
#[test]
fn the_aim_pan_target_follows_the_pair_through_the_sampler() {
	let viewport = Viewport {
		left: 0,
		top: 0,
		width: 1280,
		height: 720,
	};
	let target_for = |x: f32, y: f32| {
		let mut runner = runner();
		let me = played_at(100.0, 100.0);
		frame(&mut runner, 1000.0, me, mouse_at(x, y, 1000.0).to_vec());
		aim_pan_target(aim_input(&runner).mouse, viewport)
	};
	let measured = target_for(1240.0, 360.0);
	assert!((measured.0 - 1294.9).abs() < 0.1 && (measured.1 + 3.8).abs() < 0.1, "{measured:?}");
	assert_eq!(target_for(2000.0, 100.0), target_for(1279.0, 100.0));
}

/// O2: the offsets a reader sees at the update event are those of the frame before; the drawn offsets follow the place of this frame.
#[test]
fn a_reader_at_the_update_event_sees_the_offsets_of_the_frame_before() {
	let mut runner = runner();
	let first = frame(&mut runner, 1000.0, played_at(100.0, 100.0), vec![]);
	let second = frame(&mut runner, 1017.0, played_at(100.5, 100.0), vec![]);
	assert_eq!(second.offsets_at_update_events(), first.offsets);
	assert_ne!(second.offsets, first.offsets);
}

/// V2, V3, K12, L: what the frame state holds for the renderer, the Lua API and the audio.
#[test]
fn the_frame_state_holds_the_viewport_the_picture_size_and_the_audio_parameter() {
	let mut runner = runner();
	let state = frame(&mut runner, 1000.0, played_at(100.0, 100.0), vec![]);
	assert_eq!(state.mode, CameraMode::Stock);
	assert_eq!((state.viewport.width, state.viewport.height), (1280, 720));
	assert_eq!(state.offscreen, (1280, 720));
	assert_eq!((state.min_level, state.max_level), (0.25, 2.5));
	assert!((state.audio_zoom - (1.0 - 0.25) / 2.25).abs() < 1e-6);
	assert_eq!(state.camera_level, 0.0);
	assert!(!state.changing);
	assert_eq!(state.view_centre.x, 100.0);
}

/// Z3: after a scroll the shown zoom walks, the offscreen picture grows with it, and the frame says it is changing.
#[test]
fn the_picture_size_follows_the_walking_zoom() {
	let mut runner = runner();
	let me = played_at(100.0, 100.0);
	frame(&mut runner, 1000.0, me, vec![]);
	let wheel = RawInputEvent::analog(PhysicalKey::MouseWheelY, -1.0, 1017.0, DEVICE_ID_MOUSE);
	let started = frame(&mut runner, 1017.0, me, vec![wheel]);
	assert!(started.changing && started.zoom > 1.0 && started.zoom < 1.25);
	assert!(started.offscreen.0 > 1280);
	let landed = settle(&mut runner, 1017.0, 30, me);
	assert_eq!((landed.zoom, landed.offscreen), (1.25, (1600, 900)));
	assert!(!landed.changing);
}

/// Q281: the clean profile reports the level in a window made wider than at load; the faithful one scales it (Z9).
#[test]
fn the_wide_window_quirk_is_a_switch() {
	for (rules, expected) in [(CameraRules::FAITHFUL, 0.8), (CameraRules::CLEAN, 1.0)] {
		let mut runner = runner_with(rules, CameraOptions::default());
		let me = played_at(100.0, 100.0);
		frame(&mut runner, 1000.0, me, vec![]);
		runner.resources.write::<ViewSurface>().expect("surface").0 = Some((1600, 900));
		let state = frame(&mut runner, 1017.0, me, vec![]);
		assert!((state.zoom - expected).abs() < 1e-6, "{rules:?}: {}", state.zoom);
	}
}

/// P3 and Q280: the exact-time clock steps the pan by the frame; the whole-millisecond clock by the wall clock's milliseconds.
#[test]
fn the_pan_clock_quirk_is_a_switch() {
	let pan_after = |rules: CameraRules| {
		let mut runner = runner_with(rules, CameraOptions::default());
		let me = CharacterFacts {
			aiming: true,
			..played_at(100.0, 100.0)
		};
		frame(&mut runner, 1000.0, me, mouse_at(1240.0, 359.0, 1000.0).to_vec());
		// Frames of 16.667 ms on a clock that advances only 10 ms a frame: the quirk follows the clock, the clean rule the frame.
		let mut last = frame(&mut runner, 1010.0, me, vec![]);
		for index in 2..=60 {
			last = frame(&mut runner, 1000.0 + f64::from(index) * 10.0, me, vec![]);
		}
		last.pan.0
	};
	let quirk = pan_after(CameraRules::FAITHFUL);
	let clean = pan_after(CameraRules::CLEAN);
	assert!(
		clean > quirk + 50,
		"the frame time is longer than the clock's step: {clean} against {quirk}"
	);
}

/// The free viewer camera publishes the same frame state when nobody is played.
#[test]
fn without_a_character_the_viewer_camera_is_published() {
	let mut runner = runner();
	runner.resources.write::<ClientTicks>().expect("ticks").advance(FRAME);
	runner.tick();
	let state = *runner.resources.read::<CameraFrame>().expect("frame");
	assert_eq!(state.mode, CameraMode::FreeViewer);
	assert_eq!(state.zoom, 1.0);
}

/// F1, F3: on a stairs and in a fall the camera follows the character's continuous height: a rise of a level moves the picture down by
/// 192 units, a quarter of a level by 48, and the camera's level is the height itself while the cut-away logic keeps the whole level.
#[test]
fn the_camera_follows_the_height_on_a_stairs_and_in_a_fall() {
	let mut runner = runner();
	let at_height = |level: f64| {
		CharacterFacts::standing_at(FollowedPosition {
			x: 100.5,
			y: 100.5,
			level,
		})
	};
	let on_the_floor = frame(&mut runner, 1000.0, at_height(0.0), vec![]);
	let quarter_up = frame(&mut runner, 1017.0, at_height(0.25), vec![]);
	let a_level_up = frame(&mut runner, 1034.0, at_height(1.0), vec![]);
	assert_eq!(on_the_floor.offsets.0, quarter_up.offsets.0);
	assert_eq!(on_the_floor.offsets.1 - quarter_up.offsets.1, 48);
	assert_eq!(on_the_floor.offsets.1 - a_level_up.offsets.1, 192);
	assert_eq!(quarter_up.camera_level, 0.25);
	assert_eq!(pz_camera::logic::offsets::cutaway_level(quarter_up.camera_level), 0);
	let falling_back = frame(&mut runner, 1051.0, at_height(0.6), vec![]);
	assert_eq!(on_the_floor.offsets.1 - falling_back.offsets.1, 116);
}
