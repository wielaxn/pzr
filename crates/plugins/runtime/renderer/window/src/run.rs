//! The client runner: builds the app, opens the window and runs the frame loop that presents the pictures.
//!
//! One pass of the loop is one tick of the frame app (pump, input, update, last stages), then the same presentation steps the old
//! client's loop takes: ask the scene thread for the camera, put the newest exact picture on the window, and show it.

use std::time::{Duration, Instant};

use pz_audio::{AudioDevice, start_audio, update_audio};

use crate::display::Display;
use crate::ecs::present_plugin::PresentPlugin;
use crate::ecs::resources::aim_marker::AimMarker;
use crate::ecs::resources::client_setup::ClientSetup;
use crate::ecs::resources::composer::Composer;
use crate::ecs::resources::frame_laps::FrameLaps;
use crate::ecs::resources::late::Late;
use crate::ecs::resources::played_body_state::PlayedBodyState;
use crate::ecs::resources::played_place::PlayedCharacter;
use crate::ecs::resources::played_floor_items::PlayedFloorItems;
use crate::ecs::resources::played_object_highlights::PlayedObjectHighlights;
use crate::ecs::resources::played_object_swings::PlayedObjectSwings;
use crate::ecs::resources::played_other_bodies::PlayedOtherBodies;
use crate::ecs::resources::played_sky::PlayedSky;
use crate::ecs::resources::presentation::Presentation;
use crate::logic::engine_settings::{camera_rules, key_bindings, render_rules};
use crate::logic::frame_trace::{CameraSample, FrameSample, FrameTrace};
use crate::logic::options::Options;
use crate::logic::summary::{
	IDLE_REST, LOADING_TITLE, RunSummary, SETTLE_POLL, WINDOW_TITLE, rest_pass,
};
use crate::logic::timing::TimingLog;
use crate::logic::window_lighting::lighting_of_a_window;
use crate::play::{CameraFacts, Play, PlayInput};
use crate::renderer_choice::{measure_gpu_time, open_composer, scene_painter, warm_scene};
use crate::scene_state::SceneState;
use crate::scene_thread::{SceneStart, SceneThread};
use crate::window_gpu::open_for_window;
use pz_camera::ecs::resources::aim_input::AimInput;
use pz_camera::ecs::resources::frame::CameraFrame;
use pz_camera::ecs::resources::surface::ViewSurface;
use pz_camera::logic::actions::{held_directions, held_gait_keys};
use pz_camera::logic::aim_point::{AIM_ORIGIN_HEIGHT, MouseView, mouse_world_point};
use pz_camera::logic::zoom::ZoomLevel;
use pz_entities::hecs::Entity;
use pz_entities::{App, Runner};
use pz_input::{
	InputPlugin, PhysicalKey, ResourceActionState, ResourceInputClock, ResourceMouseState,
};
use pz_platform::{
	ClientTicks, LoopControl, PrimaryWindow, PumpMode, ResourcePumpMode, SdlBackend, Window,
	WindowEvent, WindowEvents, WindowPlugin, WindowResolution,
};
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::stopwatch::{Lap, Stopwatch};
use pz_render_shared::view::ViewStart;
use pz_stages::FrameStage;

use pz_camera::ecs::plugin::ClientControlsPlugin;
use pz_camera::logic::camera::Camera;

/// Opens the window and runs until it is closed (or the requested number of frames is shown). `start_play` is called once the scene is
/// known, with the place its shot looks at, and may start a game beside the window.
pub fn run(
	options: &Options,
	start_play: impl FnOnce(FollowedPosition) -> Result<Option<Box<dyn Play>>, String>,
) -> Result<RunSummary, String> {
	let run_started = Instant::now();
	let mut startup = Stopwatch::start();
	let rules = render_rules(options)?;
	let mut start = ViewStart::from_scene_file(&options.scene, options.shot.as_deref())?;
	start.lighting = lighting_of_a_window(&rules, start.lighting);
	let scene = SceneThread::start(SceneStart {
		install: options.install.clone(),
		rules,
		light_fps: options.lighting.light_fps,
		view_cone_opacity: options.lighting.view_cone_opacity,
		renderer: options.renderer,
		check_exact: options.check_exact,
		whole_canvases: options.whole_canvases,
		canvas_memory: options.canvas_memory,
		// pzr:dev D291 a window that starts no game from the menu (the scene viewer, `pzr play`, `pzr script`, `pzr connect`) draws a world the scene thread builds for itself, beside the simulation's own
		world: None,
	});
	startup.lap("scene file and rules");
	let (mut runner, window) = open_frame_app(options, &start)?;
	startup.lap("window");
	let surface = with_backend(&runner, |backend| backend.platform().surface(window))
		.ok_or("the window has no surface")?;
	let gpu = open_for_window(surface, &options.adapter)?;
	startup.lap("gpu");
	let painter = scene_painter(options.renderer, &gpu.context).map_err(|e| e.to_string())?;
	let warmed = warm_scene(options.renderer, &gpu.context);
	scene.give_gpu(gpu.context.clone(), painter.clone(), warmed);
	let composer = open_composer(options.renderer, &gpu.context, painter)?;
	measure_gpu_time(&composer, options.timing.is_some());
	let video_driver =
		with_backend(&runner, |backend| backend.platform().video_driver().ok()).unwrap_or_default();
	eprintln!(
		"adapter: {} ({}){}; video driver: {}",
		gpu.context.adapter_name,
		gpu.context.backend,
		if gpu.context.software {
			", software"
		} else {
			""
		},
		video_driver
	);
	let display = Display::new(
		&gpu.context,
		gpu.surface,
		&gpu.adapter,
		pixel_size(&runner, window),
		!options.no_vsync,
	)?;
	let window_size = display.size();
	startup.lap("swapchain and painter");
	let mut audio =
		start_audio(options.settings_file.as_deref(), &options.settings, &options.install)?;
	options.user_volumes.apply_to_device(&mut audio);
	startup.lap("audio");
	let start_camera = start.camera;
	let summary = RunSummary {
		shot: start.shot_name.clone(),
		renderer: options.renderer.name().to_owned(),
		adapter: gpu.context.adapter_name.clone(),
		backend: gpu.context.backend.clone(),
		software: gpu.context.software,
		video_driver,
		surface_format: format!("{:?}", display.format()),
		present_mode: format!("{:?}", display.present_mode()),
		audio_asked: audio.report().asked.name().to_owned(),
		audio_backend: format!("{:?}", audio.report().backend),
		audio_notes: audio.report().notes.clone(),
		audio_banks_loaded: audio.report().banks_loaded,
		..RunSummary::default()
	};
	let timing =
		options.timing.clone().map(|path| TimingLog::new(path, run_started, startup.into_laps()));
	let first_title = format!("{WINDOW_TITLE}: {}", start.shot_name);
	open_presentation(
		&runner,
		Opened {
			setup: ClientSetup {
				options: options.clone(),
				rules,
				start,
				window,
			},
			display,
			scene,
			composer: Composer {
				runner: composer,
				context: gpu.context.clone(),
			},
			timing,
			summary,
			window_size,
		},
	);
	let mut play = start_play(start_camera)?;
	let mut last_frame = Instant::now();
	let mut frame_trace = options.frame_trace.clone().map(FrameTrace::new);
	loop {
		let frame_started = Instant::now();
		restart_laps(&runner);
		let settling = !read_resource(&runner, |state: &SceneState| state.is_settled());
		let moving = read_resource(&runner, |frame: &CameraFrame| frame.changing);
		let needs_showing = read_resource(&runner, |p: &Presentation| p.needs_showing);
		// pzr:opt D008 only with --idle-rest does an idle window wait for events and present nothing; by default every pass presents (client_window idle_rest)
		let waits = !needs_showing && !moving && !options.shows_every_pass();
		let elapsed = frame_started.duration_since(last_frame);
		last_frame = frame_started;
		run_frame(&mut runner, run_started, elapsed, waits.then_some(wait_time(settling)));
		if let Some(reason) = read_frame_outcome(&runner, &mut audio) {
			return Err(reason);
		}
		if let Some(reason) = write_resource(&runner, |p: &mut Presentation| p.failure.take()) {
			return Err(reason);
		}
		let shown = read_resource(&runner, |frame: &CameraFrame| frame.view_centre);
		if let Some(play) = play.as_mut() {
			step_play(&runner, play.as_mut(), elapsed);
		}
		let at = followed_place(&runner);
		if let Some(trace) = frame_trace.as_mut() {
			let note = play.as_ref().and_then(|play| play.trace_note());
			trace.record(sample_of_pass(
				&runner,
				frame_started.duration_since(run_started),
				elapsed,
				shown,
				note,
			));
		}
		update_audio(&mut audio, (at.x, at.y, at.level), elapsed);
		lap_pass(&runner, "input and sound");
		let drew = read_resource(&runner, |p: &Presentation| p.drew);
		let frames_drawn = read_resource(&runner, |summary: &RunSummary| summary.frames_drawn);
		if drew && frames_drawn == 1 {
			set_title(&mut runner, window, &first_title);
		}
		let laps = take_laps(&runner);
		write_resource(&runner, |timing: &mut Late<TimingLog>| {
			if let Some(log) = timing.0.as_mut() {
				log.pass(frame_started, laps, drew);
			}
		});
		let (exit_now, needs_showing) =
			read_resource(&runner, |p: &Presentation| (p.exit_now, p.needs_showing));
		if exit_now && !needs_showing {
			break;
		}
		// pzr:dev D051 no 60 a second cap: a pass with a new picture is held only to --fps-limit, one with nothing new to a 2 ms floor; vertical sync paces it to the display's rate
		if options.shows_every_pass()
			|| drew
			|| read_resource(&runner, |frame: &CameraFrame| frame.changing)
		{
			rest_pass(options.fps_limit, drew, frame_started);
		}
	}
	if let Some(trace) = &frame_trace {
		trace.write()?;
	}
	finish_run(&runner, play)
}

/// What the pass just run did, for the frame trace: `shown` is where the camera looked while the pass made its picture.
fn sample_of_pass(
	runner: &Runner,
	at: Duration,
	elapsed: Duration,
	shown: FollowedPosition,
	note: Option<String>,
) -> FrameSample {
	FrameSample {
		at,
		elapsed,
		ticks_due: read_resource(runner, |ticks: &ClientTicks| ticks.due().ticks),
		shown,
		followed: read_resource(runner, |frame: &CameraFrame| frame.view_centre),
		picture: read_resource(runner, |p: &Presentation| p.picture_camera),
		drew: read_resource(runner, |p: &Presentation| p.drew),
		presented: read_resource(runner, |p: &Presentation| p.presented),
		note,
		camera: camera_sample(runner),
		picture_source: read_resource(runner, |p: &Presentation| p.picture_source),
		picture_age_passes: read_resource(runner, |p: &Presentation| p.picture_age_passes),
		canvas_age_passes: read_resource(runner, |p: &Presentation| p.canvas_age_passes),
		zoom_asked: read_resource(runner, |state: &SceneState| state.zoom_asked()),
		request_asked: read_resource(runner, |state: &SceneState| state.request_asked()),
		request_answered: read_resource(runner, |p: &Presentation| p.picture_request),
		canvas_number: read_resource(runner, |p: &Presentation| p.canvas_number),
		tree_probe: read_resource(runner, |state: &SceneState| state.tree_probe()),
		present: read_resource(runner, |p: &Presentation| p.present_times),
	}
}

/// The camera's numbers of the pass and the pointer, for the frame trace.
fn camera_sample(runner: &Runner) -> CameraSample {
	let frame = read_resource(runner, |frame: &CameraFrame| *frame);
	let right_button = read_resource(runner, |mouse: &ResourceMouseState| {
		mouse.is_down(PhysicalKey::MouseButtonRight)
	});
	let aim = read_resource(runner, |aim: &AimInput| *aim);
	CameraSample {
		offsets: frame.offsets,
		pan: frame.pan,
		zoom: frame.zoom,
		mouse: aim.mouse,
		right_button,
		aim_input: aim.held,
	}
}

fn wait_time(settling: bool) -> Duration {
	if settling {
		SETTLE_POLL
	} else {
		IDLE_REST
	}
}

/// Builds the frame app with the input, window and controls plugins, makes the window entity, and runs the first frame so the real
/// window exists.
fn open_frame_app(
	options: &Options,
	start: &ViewStart,
) -> Result<(Runner, Entity), String> {
	let mut app = App::new(&FrameStage::ALL);
	app.resources.insert(SdlBackend::start().map_err(|e| e.to_string())?);
	app.resources.insert(
		Camera::new(start.camera, ZoomLevel::nearest(start.zoom)).with_pan_speed(options.pan_speed),
	);
	app.add_plugin(InputPlugin);
	app.add_plugin(WindowPlugin);
	app.add_plugin(
		ClientControlsPlugin::new(camera_rules(options)?, options.camera.clone())
			.with_key_bindings(key_bindings(options)?),
	);
	app.add_plugin(PresentPlugin);
	let window = app.world.spawn((
		Window {
			title: format!("{WINDOW_TITLE}: {LOADING_TITLE}"),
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
	runner.tick();
	let failure =
		runner.resources.read::<LoopControl>().and_then(|control| control.failure.clone());
	failure.map_or(Ok((runner, window)), Err)
}

/// Runs one frame: the clocks are set, then the stages run.
pub(crate) fn run_frame(
	runner: &mut Runner,
	run_started: Instant,
	elapsed: Duration,
	wait: Option<Duration>,
) {
	if let Some(mut clock) = runner.resources.write::<ResourceInputClock>() {
		clock.begin_frame(run_started.elapsed().as_secs_f64() * 1000.0);
	}
	if let Some(mut ticks) = runner.resources.write::<ClientTicks>() {
		ticks.advance(elapsed);
	}
	// pzr:dev D016 the pump waits inside the tick, so the wait lap of the timing log also holds the input work
	if let Some(mut pump) = runner.resources.write::<ResourcePumpMode>() {
		pump.mode = wait.map_or(PumpMode::Poll, PumpMode::Wait);
	}
	runner.tick();
}

/// Pauses the sound while the window has no focus. A failure of the window ends the run: its reason.
fn read_frame_outcome(
	runner: &Runner,
	audio: &mut AudioDevice,
) -> Option<String> {
	if let Some(events) = runner.resources.read::<WindowEvents>() {
		for event in &events.events {
			match event {
				WindowEvent::FocusLost {
					..
				} => audio.pause_for_focus(true),
				WindowEvent::FocusGained {
					..
				} => audio.pause_for_focus(false),
				_ => {}
			}
		}
	}
	runner.resources.read::<LoopControl>().and_then(|control| control.failure.clone())
}

/// What the program makes once the window and the GPU are open, for the presentation systems.
struct Opened {
	setup: ClientSetup,
	display: Display,
	scene: SceneThread,
	composer: Composer,
	timing: Option<TimingLog>,
	summary: RunSummary,
	/// The picture's size at the first frame: the window's size when the world loads (the camera's Z9).
	window_size: (u32, u32),
}

/// Fills the slots of the presentation plugin: from the next frame the presentation systems run.
fn open_presentation(
	runner: &Runner,
	opened: Opened,
) {
	write_resource(runner, |display: &mut Late<Display>| display.0 = Some(opened.display));
	write_resource(runner, |scene: &mut Late<SceneThread>| scene.0 = Some(opened.scene));
	write_resource(runner, |composer: &mut Late<Composer>| composer.0 = Some(opened.composer));
	write_resource(runner, |timing: &mut Late<TimingLog>| timing.0 = opened.timing);
	write_resource(runner, |summary: &mut RunSummary| *summary = opened.summary);
	write_resource(runner, |presentation: &mut Presentation| presentation.needs_showing = true);
	write_resource(runner, |surface: &mut ViewSurface| surface.0 = Some(opened.window_size));
	write_resource(runner, |marker: &mut AimMarker| {
		*marker = AimMarker::of_run(
			opened.setup.options.aim_marker.clone(),
			opened.setup.options.install.clone(),
		);
	});
	write_resource(runner, |setup: &mut Late<ClientSetup>| setup.0 = Some(opened.setup));
}

pub(crate) fn read_resource<R: Send + Sync + 'static, T>(
	runner: &Runner,
	read: impl FnOnce(&R) -> T,
) -> T {
	read(&runner.resources.read::<R>().expect("the presentation plugin inserts it"))
}

pub(crate) fn write_resource<R: Send + Sync + 'static, T>(
	runner: &Runner,
	write: impl FnOnce(&mut R) -> T,
) -> T {
	write(&mut runner.resources.write::<R>().expect("the presentation plugin inserts it"))
}

/// Starts timing the steps of a new pass.
fn restart_laps(runner: &Runner) {
	write_resource(runner, |laps: &mut FrameLaps| laps.0 = Stopwatch::start());
}

fn lap_pass(
	runner: &Runner,
	name: &'static str,
) {
	write_resource(runner, |laps: &mut FrameLaps| laps.0.lap(name));
}

/// The steps of the pass that ended.
fn take_laps(runner: &Runner) -> Vec<Lap> {
	write_resource(runner, |laps: &mut FrameLaps| {
		std::mem::replace(&mut laps.0, Stopwatch::start()).into_laps()
	})
}

pub(crate) fn with_backend<T>(
	runner: &Runner,
	use_backend: impl FnOnce(&SdlBackend) -> Option<T>,
) -> Option<T> {
	let backend = runner.resources.read::<SdlBackend>()?;
	use_backend(&backend)
}

pub(crate) fn pixel_size(
	runner: &Runner,
	window: Entity,
) -> (u32, u32) {
	with_backend(runner, |backend| backend.platform().pixel_size(window)).unwrap_or((0, 0))
}

fn set_title(
	runner: &mut Runner,
	window: Entity,
	title: &str,
) {
	if let Ok(config) = runner.world.query_one_mut::<&mut Window>(window) {
		config.title = title.to_owned();
	}
}

/// Gives the play the keys held and the time that passed, and keeps where it says the character is. The next frame's follow system
/// points the camera at the place between the last two updates.
pub(crate) fn step_play(
	runner: &Runner,
	play: &mut dyn Play,
	elapsed: Duration,
) {
	let (held, gait) = read_resource(runner, |actions: &ResourceActionState| {
		(held_directions(actions), held_gait_keys(actions))
	});
	let camera = camera_facts(runner);
	if let Some(place) = play.step(PlayInput {
		held,
		gait,
		elapsed,
		camera,
	}) {
		write_resource(runner, |character: &mut PlayedCharacter| character.0 = Some(place));
	}
	if let Some(body) = play.played_body() {
		write_resource(runner, |state: &mut PlayedBodyState| state.set(body));
	}
	write_resource(runner, |sky: &mut PlayedSky| {
		sky.climate = play.live_climate();
		sky.weather = play.live_weather();
	});
	if let Some(highlights) = play.object_highlights() {
		write_resource(runner, |held: &mut PlayedObjectHighlights| held.set(highlights));
	}
	if let Some(items) = play.floor_items() {
		write_resource(runner, |held: &mut PlayedFloorItems| held.set(items));
	}
	if let Some(swings) = play.object_swings() {
		write_resource(runner, |held: &mut PlayedObjectSwings| held.set(swings));
	}
	if let Some(bodies) = play.other_bodies() {
		write_resource(runner, |held: &mut PlayedOtherBodies| held.bodies = bodies);
	}
	write_resource(runner, |marker: &mut AimMarker| {
		marker.scripted_pointer = play.scripted_pointer()
	});
}

/// The camera's numbers of this pass and the aim input the camera sampled (one sample, shared with the pan), for a game that aims with it:
/// while aiming, the world point the mouse is over at the height of the player's chest (player-locomotion PL-T1).
fn camera_facts(runner: &Runner) -> CameraFacts {
	let aim = read_resource(runner, |aim: &AimInput| *aim);
	read_resource(runner, |frame: &CameraFrame| CameraFacts {
		centre: (frame.view_centre.x, frame.view_centre.y),
		pan: frame.pan,
		zoom: frame.zoom,
		aiming: aim.held,
		attack_held: aim.attack_held,
		aim_point: aim.held.then(|| {
			let view = MouseView {
				offsets: frame.offsets,
				zoom: frame.zoom,
				viewport: frame.viewport,
				level: f64::from(frame.camera_level),
			};
			mouse_world_point(&view, aim.mouse, AIM_ORIGIN_HEIGHT)
		}),
	})
}

/// Where the camera follows the character as of the pass that just ended: the place its next picture is drawn at, or the camera's own
/// place when nothing is played.
pub(crate) fn followed_place(runner: &Runner) -> FollowedPosition {
	read_resource(runner, |character: &PlayedCharacter| character.0.map(|place| place.shown()))
		.unwrap_or_else(|| read_resource(runner, |frame: &CameraFrame| frame.view_centre))
}

/// Writes the timing log, ends the play, and completes the report of the run with what the frame app and the scene state know.
fn finish_run(
	runner: &Runner,
	play: Option<Box<dyn Play>>,
) -> Result<RunSummary, String> {
	read_resource(runner, |timing: &Late<TimingLog>| {
		timing.0.as_ref().map_or(Ok(()), TimingLog::write)
	})?;
	let mut summary = write_resource(runner, |summary: &mut RunSummary| std::mem::take(summary));
	summary.play = play.map(|mut play| {
		let held = play.summary();
		play.finish();
		held
	});
	summary.ticks = runner.resources.read::<ClientTicks>().map_or(0, |ticks| ticks.total_ticks());
	summary.window_size = read_resource(runner, |display: &Late<Display>| display.get().size());
	read_resource(runner, |state: &SceneState| state.record_into(&mut summary));
	let (camera, zoom) =
		read_resource(runner, |frame: &CameraFrame| (frame.view_centre, frame.zoom));
	summary.zoom = f64::from(zoom);
	summary.camera = [camera.x, camera.y, camera.level];
	Ok(summary)
}
