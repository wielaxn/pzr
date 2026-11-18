//! The world under the interface of a game: opened when the interface enters a game (the scene thread starts, the compose app opens, the camera
//! takes the played character's place) and closed when it leaves, so the one window shows the menu, then the world with the interface over it, then
//! the menu again.
//!
//! The layer is the filled slots of the presentation plugin: the window loop of [`crate::menu_window`] asks [`is_open`], and the presentation
//! systems run while it is.

use pz_camera::ecs::resources::follow::{CameraWorld, FollowedCharacter};
use pz_camera::ecs::resources::frame::CameraFrame;
use pz_camera::ecs::resources::surface::ViewSurface;
use pz_camera::logic::camera::Camera;
use pz_camera::logic::zoom::ZoomLevel;
use pz_entities::Runner;
use pz_entities::hecs::Entity;
use pz_render_shared::gpu::GpuContext;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::scene::Facing;
use pz_render_shared::view::{Lighting, ViewStart};

use crate::display::Display;
use crate::ecs::present_plugin::presentation_is_open;
use crate::ecs::resources::aim_marker::AimMarker;
use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::composer::Composer;
use crate::ecs::resources::game_world::GameWorld;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::played_body_state::PlayedBodyState;
use crate::ecs::resources::played_place::PlayedCharacter;
use crate::ecs::resources::played_floor_items::PlayedFloorItems;
use crate::ecs::resources::played_object_highlights::PlayedObjectHighlights;
use crate::ecs::resources::played_object_swings::PlayedObjectSwings;
use crate::ecs::resources::played_other_bodies::PlayedOtherBodies;
use crate::ecs::resources::played_sky::PlayedSky;
use crate::ecs::resources::presentation::Presentation;
use crate::logic::engine_settings::render_rules;
use crate::logic::options::Options;
use crate::logic::timing::TimingLog;
use crate::logic::window_lighting::lighting_of_a_window;
use crate::play::Play;
use crate::renderer_choice::{measure_gpu_time, open_composer, scene_painter, warm_scene};
use crate::run::{read_resource, write_resource};
use crate::scene_state::SceneState;
use crate::scene_thread::{SceneStart, SceneThread};

/// The name of the view a played game starts from.
const GAME_SHOT: &str = "game";
/// The zoom a played game starts at (the stock's resting zoom).
const GAME_START_ZOOM: f64 = 1.0;
/// The way the camera of a played game looks until the character turns.
const GAME_START_FACING: Facing = Facing::South;

/// Whether the world is shown under the interface now.
pub(crate) fn is_open(runner: &Runner) -> bool {
	presentation_is_open(&runner.resources)
}

/// What opening the layer needs of the window.
pub(crate) struct LayerSetup<'a> {
	pub options: &'a Options,
	pub window: Entity,
	pub context: &'a GpuContext,
}

/// Opens the layer for `play`, with the camera on `place`: the world is built on the scene thread, which waits for the picture the window shows.
pub(crate) fn open(
	runner: &Runner,
	setup: &LayerSetup<'_>,
	play: &dyn Play,
	place: FollowedPosition,
) -> Result<(), String> {
	let options = setup.options;
	let rules = render_rules(options)?;
	let start = ViewStart {
		shot_name: GAME_SHOT.to_owned(),
		camera: place,
		facing: GAME_START_FACING,
		zoom: GAME_START_ZOOM,
		lighting: lighting_of_a_window(&rules, Lighting::FieldOfView),
	};
	let shared_world = play.scene_world();
	let scene = SceneThread::start(SceneStart {
		install: options.install.clone(),
		rules,
		light_fps: options.lighting.light_fps,
		view_cone_opacity: options.lighting.view_cone_opacity,
		renderer: options.renderer,
		check_exact: options.check_exact,
		whole_canvases: options.whole_canvases,
		canvas_memory: options.canvas_memory,
		world: shared_world.clone(),
	});
	let painter = scene_painter(options.renderer, setup.context).map_err(|e| e.to_string())?;
	let warmed = warm_scene(options.renderer, setup.context);
	scene.give_gpu(setup.context.clone(), painter.clone(), warmed);
	let composer = open_composer(options.renderer, setup.context, painter)?;
	measure_gpu_time(&composer, false);
	let window_size = read_resource(runner, |display: &Late<Display>| display.get().size());
	write_resource(runner, |camera: &mut Camera| {
		*camera = Camera::new(place, ZoomLevel::nearest(GAME_START_ZOOM))
			.with_pan_speed(options.pan_speed);
	});
	write_resource(runner, |surface: &mut ViewSurface| surface.0 = Some(window_size));
	write_resource(runner, |marker: &mut AimMarker| {
		*marker = AimMarker::of_run(options.aim_marker.clone(), options.install.clone());
	});
	write_resource(runner, |state: &mut SceneState| *state = SceneState::default());
	write_resource(runner, |world: &mut GameWorld| world.0 = shared_world);
	write_resource(runner, |timing: &mut Late<TimingLog>| {
		timing.0 = options
			.timing
			.clone()
			.map(|path| TimingLog::new(path, std::time::Instant::now(), Vec::new()));
	});
	write_resource(runner, |presentation: &mut Presentation| {
		*presentation = Presentation {
			needs_showing: true,
			present_by_loop: true,
			..Presentation::default()
		};
	});
	write_resource(runner, |slot: &mut Late<SceneThread>| slot.0 = Some(scene));
	write_resource(runner, |slot: &mut Late<Composer>| {
		slot.0 = Some(Composer {
			runner: composer,
			context: setup.context.clone(),
		});
	});
	write_resource(runner, |slot: &mut Late<ClientSetup>| {
		slot.0 = Some(ClientSetup {
			options: options.clone(),
			rules,
			start,
			window: setup.window,
		});
	});
	Ok(())
}

/// Closes the layer: the scene thread stops and the camera and the presentation forget the game. The timing log of the game is written first when the run
/// asked for one (`--timing FILE`); the layer is closed even when it cannot be written.
pub(crate) fn close(runner: &Runner) -> Result<(), String> {
	let written = write_timing_log(runner);
	write_resource(runner, |slot: &mut Late<ClientSetup>| slot.0 = None);
	write_resource(runner, |slot: &mut Late<TimingLog>| slot.0 = None);
	write_resource(runner, |slot: &mut Late<Composer>| slot.0 = None);
	write_resource(runner, |slot: &mut Late<SceneThread>| slot.0 = None);
	write_resource(runner, |presentation: &mut Presentation| {
		*presentation = Presentation::default()
	});
	write_resource(runner, |state: &mut SceneState| *state = SceneState::default());
	write_resource(runner, |world: &mut GameWorld| world.0 = None);
	write_resource(runner, |character: &mut PlayedCharacter| character.0 = None);
	write_resource(runner, |body: &mut PlayedBodyState| *body = PlayedBodyState::default());
	write_resource(runner, |sky: &mut PlayedSky| *sky = PlayedSky::default());
	write_resource(runner, |items: &mut PlayedFloorItems| *items = PlayedFloorItems::default());
	write_resource(runner, |swings: &mut PlayedObjectSwings| *swings = PlayedObjectSwings::default());
	write_resource(runner, |highlights: &mut PlayedObjectHighlights| {
		*highlights = PlayedObjectHighlights::default()
	});
	write_resource(runner, |others: &mut PlayedOtherBodies| *others = PlayedOtherBodies::default());
	write_resource(runner, |marker: &mut AimMarker| *marker = AimMarker::default());
	write_resource(runner, |followed: &mut FollowedCharacter| followed.0 = None);
	write_resource(runner, |world: &mut CameraWorld| *world = CameraWorld::default());
	write_resource(runner, |frame: &mut CameraFrame| *frame = CameraFrame::default());
	write_resource(runner, |surface: &mut ViewSurface| surface.0 = None);
	written
}

/// Writes the timing log of the game that ends, when the run asked for one.
fn write_timing_log(runner: &Runner) -> Result<(), String> {
	read_resource(runner, |timing: &Late<TimingLog>| {
		timing.0.as_ref().map_or(Ok(()), TimingLog::write)
	})
}
