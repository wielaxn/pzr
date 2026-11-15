//! The window of the normal start (`pz-client` with no command): each pass asks a source for the draw list of one interface frame, paints it
//! with the interface painter onto the window's picture and presents it. The mouse and the keys reach the interface through the source.

use std::sync::Arc;
use std::time::{Duration, Instant};

use pz_camera::ecs::plugin::ClientControlsPlugin;
use pz_camera::ecs::resources::follow::CameraWorld;
use pz_camera::logic::camera::Camera;
use pz_camera::logic::zoom::ZoomLevel;
use pz_entities::{App, Runner};
use pz_input::InputPlugin;
use pz_platform::{
	LoopControl, PrimaryWindow, PumpMode, ResourcePumpMode, SdlBackend, Window, WindowPlugin,
	WindowResolution,
};
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::types::preview_scene::PreviewScene;
use pz_render_ui::{
	Background, ElementId, HostInput, InterfaceTextures, ModelSource, NoModels, PointerMode, UiFrame, UiPainter,
};
use pz_stages::FrameStage;

use crate::display::{Display, Presented};
use crate::ecs::present_plugin::PresentPlugin;
use crate::ecs::resources::aim_marker::AimMarker;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::presentation::Presentation;
use crate::logic::engine_settings::{camera_rules, key_bindings};
use crate::logic::options::Options;
use crate::logic::summary::{RunSummary, WINDOW_TITLE, handle_capture, rest_pass};
use crate::menu_input::InputFeed;
use crate::play::{Play, PlayInput, PlayedPlace};
use crate::preview_renderer::PreviewRenderer;
use crate::run::{pixel_size, read_resource, run_frame, step_play, write_resource};
use crate::scene_state::SceneState;
use crate::window_gpu::open_for_window;
use crate::world_layer::{self, LayerSetup};

/// The title of the window while the menu shows.
const MENU_TITLE: &str = "menu";
/// What is under the interface frame: black, as the screen is before anything is drawn.
// pzr:dev D184 the menu is painted over black where the program gives no background picture; the stock draws its own picture or video behind the interface
const BACKGROUND: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

/// Where the draw lists come from: the host of the shipped interface Lua.
pub trait MenuFrames {
	/// Runs one frame of the interface at `now_ms` on a window of `window` pixels and gives its draw list.
	fn frame(
		&mut self,
		now_ms: f64,
		window: (u32, u32),
	) -> Result<UiFrame, String>;

	/// The textures of the install the draw lists refer to.
	fn textures(&self) -> Arc<InterfaceTextures>;

	/// Hands the devices the window's mouse and keys go to to `change`, before each frame.
	fn with_input(
		&mut self,
		change: &mut dyn FnMut(&mut HostInput),
	);

	/// How the window's own pointer is treated now (spec/ui/widgets-java.md V11).
	fn pointer_mode(&self) -> PointerMode;

	/// The engine's own picture behind the interface for the frame just made (the title screen's background); none: black.
	fn background(&mut self) -> Option<UiFrame> {
		None
	}

	/// Whether the interface asked for the program to end (the menu's QUIT, `quitToDesktop`).
	fn wants_to_stop(&self) -> bool {
		false
	}

	/// The install folder the model previews of the interface read their bodies, clothes and clips from; none: the previews draw nothing.
	fn install_folder(&self) -> Option<std::path::PathBuf> {
		None
	}

	/// The scene of each model preview the frame draws (the elements its quads name), as the interface's settings and the character's look make
	/// it now.
	fn preview_scenes(
		&mut self,
		_frame: &UiFrame,
	) -> Vec<(ElementId, PreviewScene)> {
		Vec::new()
	}

	/// The game the interface entered, once it has: the window then shows its world under the interface, gives it the keys and the time of each
	/// frame, and closes the world again when this is `None` (the game was left).
	fn game(&mut self) -> Option<&mut dyn Play> {
		None
	}
}

/// Opens the window and shows the frames of `menu` until the window is closed, or `options.frames` frames are shown; the last frame is written
/// where `options.capture` says. When the interface enters a game ([`MenuFrames::game`]) the window shows the game's world under the interface in
/// this same window, and the menu again when the game is left.
pub fn run_menu(
	options: &Options,
	menu: &mut dyn MenuFrames,
) -> Result<RunSummary, String> {
	let run_started = Instant::now();
	let (mut runner, window) = open_frame_app(options)?;
	let surface = runner
		.resources
		.read::<SdlBackend>()
		.and_then(|backend| backend.platform().surface(window))
		.ok_or("the window has no surface")?;
	let gpu = open_for_window(surface, &options.adapter)?;
	let display = Display::new(
		&gpu.context,
		gpu.surface,
		&gpu.adapter,
		pixel_size(&runner, window),
		!options.no_vsync,
	)?;
	let summary = RunSummary {
		renderer: "interface painter".to_owned(),
		adapter: gpu.context.adapter_name.clone(),
		backend: gpu.context.backend.clone(),
		software: gpu.context.software,
		surface_format: format!("{:?}", display.format()),
		present_mode: format!("{:?}", display.present_mode()),
		..RunSummary::default()
	};
	write_resource(&runner, |slot: &mut Late<Display>| slot.0 = Some(display));
	write_resource(&runner, |held: &mut RunSummary| *held = summary);
	let layer = LayerSetup {
		options,
		window,
		context: &gpu.context,
	};
	let mut painter = UiPainter::new(&gpu.context);
	let mut previews = menu.install_folder().map(|install| PreviewRenderer::new(&gpu.context, &install));
	let textures = menu.textures();
	let mut feed = InputFeed::default();
	let mut last_frame = Instant::now();
	loop {
		let frame_started = Instant::now();
		let elapsed = frame_started.duration_since(last_frame);
		last_frame = frame_started;
		run_frame(&mut runner, run_started, elapsed, None);
		let (stop, failure) = runner
			.resources
			.read::<LoopControl>()
			.map(|control| (control.stop_requested, control.failure.clone()))
			.unwrap_or_default();
		if let Some(reason) = failure {
			return Err(reason);
		}
		if let Some(reason) = write_resource(&runner, |p: &mut Presentation| p.failure.take()) {
			return Err(reason);
		}
		write_resource(&runner, |slot: &mut Late<Display>| {
			slot.get_mut().resize(pixel_size(&runner, window));
		});
		let size = read_resource(&runner, |slot: &Late<Display>| slot.get().size());
		menu.with_input(&mut |input| feed.feed(&runner.resources, input));
		let now_ms = started_ms(run_started);
		let frame = menu.frame(now_ms, size)?;
		let world_shown = follow_game(&runner, &layer, menu, elapsed)?;
		show_pointer(&mut runner, window, menu.pointer_mode(), world_shown);
		let behind = menu.background();
		let last = stop
			|| menu.wants_to_stop()
			|| (options.frames > 0 && frames_presented(&runner) + 1 >= options.frames);
		if let Some(renderer) = &mut previews {
			renderer.set_scenes(menu.preview_scenes(&frame));
		}
		let capture = last && options.capture_or_report();
		let shown = write_resource(&runner, |slot: &mut Late<Display>| {
			show_frame(
				slot.get_mut(),
				&mut painter,
				&textures,
				&frame,
				behind.as_ref(),
				previews.as_mut().map_or(&mut NoModels as &mut dyn ModelSource, |renderer| renderer),
				world_shown,
				capture,
			)
		})?;
		match shown {
			Presented::Shown(captured) => {
				write_resource(&runner, |summary: &mut RunSummary| {
					summary.frames_presented += 1;
					summary.frames_drawn += 1;
					if let Some(picture) = captured {
						handle_capture(options, &picture, summary)?;
					}
					Ok::<(), String>(())
				})?;
			}
			Presented::Skipped => std::thread::sleep(SKIPPED_FRAME_REST),
		}
		if last {
			break;
		}
		rest_pass(options.fps_limit, true, frame_started);
	}
	let mut summary = write_resource(&runner, |held: &mut RunSummary| std::mem::take(held));
	if world_layer::is_open(&runner) {
		read_resource(&runner, |state: &SceneState| state.record_into(&mut summary));
	}
	world_layer::close(&runner)?;
	summary.window_size = read_resource(&runner, |slot: &Late<Display>| slot.get().size());
	Ok(summary)
}

fn started_ms(run_started: Instant) -> f64 {
	run_started.elapsed().as_secs_f64() * 1000.0
}

fn frames_presented(runner: &Runner) -> u64 {
	read_resource(runner, |summary: &RunSummary| summary.frames_presented)
}

// pzr:dev D272 the interface frame is built before the game's updates of the frame run, and the updates run at the fixed rate, so the update events fire once for each update
/// Opens or closes the world under the interface as the game comes and goes, and steps the game when there is one. True while the world is shown.
fn follow_game(
	runner: &Runner,
	layer: &LayerSetup<'_>,
	menu: &mut dyn MenuFrames,
	elapsed: Duration,
) -> Result<bool, String> {
	let open = world_layer::is_open(runner);
	let Some(game) = menu.game() else {
		if open {
			world_layer::close(runner)?;
		}
		return Ok(false);
	};
	if !open {
		let place = first_place(game);
		world_layer::open(runner, layer, game, place)?;
	}
	write_resource(runner, |world: &mut CameraWorld| world.game_paused = game.is_paused());
	step_play(runner, game, elapsed);
	Ok(true)
}

/// Where the game's character stands before its first frame: the camera starts there.
fn first_place(game: &mut dyn Play) -> FollowedPosition {
	let place = game.step(PlayInput::default()).map(|place: PlayedPlace| place.shown());
	place.unwrap_or(FollowedPosition {
		x: 0.0,
		y: 0.0,
		level: 0.0,
	})
}

/// Paints one frame of the interface and presents it: over a copy of the world's picture when the world is shown (the picture itself stays the world's
/// alone), on its own picture otherwise (the menu, with the engine's own background behind the interface when the frame has one).
fn show_frame(
	display: &mut Display,
	painter: &mut UiPainter,
	textures: &Arc<InterfaceTextures>,
	frame: &UiFrame,
	behind: Option<&UiFrame>,
	models: &mut dyn ModelSource,
	world_shown: bool,
	capture: bool,
) -> Result<Presented, String> {
	let size = display.size();
	if world_shown {
		let target = display.overlay_target().create_view(&Default::default());
		let _ = painter.paint_with_models(frame, textures, &target, size, Background::KeepTarget, models);
		return display.present_overlay(capture);
	}
	let target = display.picture_target().create_view(&Default::default());
	match behind {
		Some(behind) => {
			let _ = painter.paint(behind, textures, &target, size, Background::Clear(BACKGROUND));
			let _ = painter.paint_with_models(frame, textures, &target, size, Background::KeepTarget, models);
		}
		None => {
			let _ = painter.paint_with_models(frame, textures, &target, size, Background::Clear(BACKGROUND), models);
		}
	}
	display.present(capture)
}

// pzr:dev D203 the captured pointer mode hides the window's pointer and the engine draws its own, but the system pointer is not confined to the window
/// Shows or hides the operating system's pointer over the window: it is shown only in the shown mode (the engine draws the pointer itself when
/// it is captured, spec/ui/widgets-java.md V11), and not while the played character aims with the pointer hidden.
fn show_pointer(
	runner: &mut Runner,
	window: pz_entities::hecs::Entity,
	mode: PointerMode,
	world_shown: bool,
) {
	let hidden_by_aim =
		world_shown && read_resource(runner, |marker: &AimMarker| marker.hides_pointer);
	let visible = pz_render_ui::os_pointer_visible(mode) && !hidden_by_aim;
	if let Ok(config) = runner.world.query_one_mut::<&mut Window>(window) {
		config.cursor_visible = visible;
	}
}

/// How long to rest when the window cannot be drawn to (minimised): the loop tries again.
const SKIPPED_FRAME_REST: Duration = Duration::from_millis(16);

/// The frame app with the window, input and camera plugins and the presentation plugin (idle until a game's world is opened), the window made and
/// the first frame run so the real window exists.
fn open_frame_app(options: &Options) -> Result<(Runner, pz_entities::hecs::Entity), String> {
	let mut app = App::new(&FrameStage::ALL);
	app.resources.insert(SdlBackend::start().map_err(|e| e.to_string())?);
	app.resources.insert(
		Camera::new(
			FollowedPosition {
				x: 0.0,
				y: 0.0,
				level: 0.0,
			},
			ZoomLevel::nearest(1.0),
		)
		.with_pan_speed(options.pan_speed),
	);
	app.add_plugin(InputPlugin);
	app.add_plugin(WindowPlugin);
	// the interface owns Escape (the pause screen), so the camera's quit action is left out
	app.add_plugin(
		ClientControlsPlugin::new(camera_rules(options)?, options.camera.clone())
			.with_key_bindings(key_bindings(options)?)
			.without_quit_action(),
	);
	app.add_plugin(PresentPlugin);
	let window = app.world.spawn((
		Window {
			title: format!("{WINDOW_TITLE}: {MENU_TITLE}"),
			resolution: WindowResolution {
				width: options.size.0,
				height: options.size.1,
			},
			resizable: options.resizable,
			..Window::default()
		},
		PrimaryWindow,
	));
	let mut runner = app.finish().map_err(|e| format!("{e:?}"))?;
	if let Some(mut pump) = runner.resources.write::<ResourcePumpMode>() {
		pump.mode = PumpMode::Poll;
	}
	runner.tick();
	let failure =
		runner.resources.read::<LoopControl>().and_then(|control| control.failure.clone());
	failure.map_or(Ok((runner, window)), Err)
}
