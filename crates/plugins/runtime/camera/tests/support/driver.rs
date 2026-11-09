//! Runs the camera plugin a frame at a time with the inputs of a recorded frame.

use std::time::Duration;

use pz_camera::ecs::plugin::ClientControlsPlugin;
use pz_camera::ecs::resources::follow::{
	CameraWorld, CharacterFacts, FollowedCharacter, VehicleFacts,
};
use pz_camera::ecs::resources::frame::CameraFrame;
use pz_camera::ecs::resources::options::CameraOptions;
use pz_camera::ecs::resources::pan_memory::PanMemory;
use pz_camera::ecs::resources::surface::ViewSurface;
use pz_camera::logic::camera::Camera;
use pz_camera::logic::pan_motion::PanState;
use pz_camera::logic::rules::CameraRules;
use pz_camera::logic::zoom::ZoomLevel;
use pz_camera::logic::zoom_state::ZoomState;
use pz_entities::{App, Runner};
use pz_input::{
	DEVICE_ID_KEYBOARD, DEVICE_ID_MOUSE, InputPlugin, PhysicalKey, RawInputEvent,
	ResourceInputClock, ResourceRawInput,
};
use pz_platform::{ClientTicks, WindowPlugin};
use pz_render_shared::projection::FollowedPosition;
use pz_stages::FrameStage;

/// What one recorded frame gives the camera.
#[derive(Debug, Clone, Default)]
pub struct FrameInput {
	pub now_ms: f64,
	pub place: (f64, f64, f64),
	pub character: Option<CharacterOverrides>,
	pub mouse: Option<(f32, f32)>,
	/// Wheel steps this frame: positive zooms in.
	pub wheel: f32,
	pub pan_key: Option<bool>,
	pub paused: bool,
}

/// The facts of the followed character the scripts changed.
#[derive(Debug, Clone, Copy, Default)]
pub struct CharacterOverrides {
	pub aiming: bool,
	pub climbing: bool,
	pub indoors: bool,
	pub running: bool,
	pub render_offset: f32,
	pub vehicle_body_level: Option<f32>,
}

pub struct Driver {
	runner: Runner,
	frame_time: Duration,
	last_pan_key: bool,
}

impl Driver {
	/// A camera for a window of `window` pixels that takes frames `frame_seconds` apart.
	pub fn new(
		window: (u32, u32),
		frame_seconds: f64,
		rules: CameraRules,
		options: CameraOptions,
	) -> Driver {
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
		runner.resources.write::<ViewSurface>().expect("surface").0 = Some(window);
		Driver {
			runner,
			frame_time: Duration::from_secs_f64(frame_seconds),
			last_pan_key: false,
		}
	}

	pub fn resize(
		&mut self,
		window: (u32, u32),
	) {
		self.runner.resources.write::<ViewSurface>().expect("surface").0 = Some(window);
	}

	/// Runs one frame and returns the state it published.
	pub fn frame(
		&mut self,
		input: &FrameInput,
	) -> CameraFrame {
		let mut facts = CharacterFacts::standing_at(FollowedPosition {
			x: input.place.0,
			y: input.place.1,
			level: input.place.2,
		});
		if let Some(set) = input.character {
			facts.aiming = set.aiming;
			facts.climbing = set.climbing;
			facts.indoors = set.indoors;
			facts.running_or_sprinting = set.running;
			facts.render_offset = set.render_offset;
			facts.vehicle = set.vehicle_body_level.map(|body_level| VehicleFacts {
				body_level,
				..VehicleFacts::default()
			});
		}
		*self.runner.resources.write::<FollowedCharacter>().expect("follow") =
			FollowedCharacter(Some(facts));
		self.runner.resources.write::<CameraWorld>().expect("world").game_paused = input.paused;
		let events = self.events(input);
		self.runner.resources.write::<ResourceRawInput>().expect("raw").events.extend(events);
		self.runner
			.resources
			.write::<ResourceInputClock>()
			.expect("clock")
			.begin_frame(input.now_ms);
		self.runner.resources.write::<ClientTicks>().expect("ticks").advance(self.frame_time);
		self.runner.tick();
		*self.runner.resources.read::<CameraFrame>().expect("frame")
	}

	fn events(
		&mut self,
		input: &FrameInput,
	) -> Vec<RawInputEvent> {
		let at = input.now_ms;
		let mut events = Vec::new();
		if let Some((x, y)) = input.mouse {
			events.push(RawInputEvent::analog(PhysicalKey::MousePositionX, x, at, DEVICE_ID_MOUSE));
			events.push(RawInputEvent::analog(PhysicalKey::MousePositionY, y, at, DEVICE_ID_MOUSE));
		}
		if input.wheel != 0.0 {
			events.push(RawInputEvent::analog(
				PhysicalKey::MouseWheelY,
				input.wheel,
				at,
				DEVICE_ID_MOUSE,
			));
		}
		if let Some(held) = input.pan_key.filter(|held| *held != self.last_pan_key) {
			events.push(RawInputEvent::button(PhysicalKey::KeyP, held, at, DEVICE_ID_KEYBOARD));
			self.last_pan_key = held;
		}
		events
	}

	/// Binds the key the replays use for the pan key (unbound in the stock until a script binds it).
	pub fn bind_pan_key(&mut self) {
		use pz_camera::types::client_action::ClientAction;
		use pz_input::logic::input_map::input_map_bind_button;
		use pz_input::{IntoAction, ResourceInputMap};
		let mut map = self.runner.resources.write::<ResourceInputMap>().expect("map");
		input_map_bind_button(&mut map, ClientAction::PanCamera.into_action(), PhysicalKey::KeyP);
	}

	/// Starts the zoom at a shown level and target.
	pub fn restore_zoom(
		&mut self,
		shown: f32,
		target: f32,
	) {
		self.runner.resources.write::<ZoomState>().expect("zoom").restore(shown, target);
	}

	/// Starts the pan at a state.
	pub fn restore_pan(
		&mut self,
		x: f32,
		y: f32,
	) {
		self.runner.resources.write::<PanMemory>().expect("pan").state = PanState {
			x,
			y,
		};
	}
}
