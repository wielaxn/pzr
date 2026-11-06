//! The client's main loop: read events, run the updates that are due, draw when the view changed, show the picture.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use pz_platform::{
	InputEvent, InputKind, Key, Platform, PlatformError, TickDriver, Window, WindowOptions,
};
use pz_render_shared::output::{Picture, sha256_hex, write_png_file};
use pz_render_shared::rules::RenderRules;
use pz_render_shared::stopwatch::{Lap, Stopwatch};
use pz_render_shared::view::{ViewDescription, ViewStart, WorldPainter};

use pz_audio::{LocalPlayerId, Pose};

use crate::audio::{ClientAudio, audio_choice, audio_variable};
use crate::display::{Display, Presented};
use crate::gpu::open_for_window;
use crate::options::Options;
use crate::scene::{Canvas, SceneMessage, SceneStart, SceneThread};
use crate::timing::{TimingLog, WAIT_STEP};
use crate::view::ViewState;
use crate::views::{choose_painter, render_rules};
use crate::zoom::ZoomLevel;

const WINDOW_TITLE: &str = "pzr";
const LOADING_TITLE: &str = "pzr: loading the world";
/// When the display does not pace the frames, they are held to this length (60 per second).
const UNPACED_FRAME: Duration = Duration::from_nanos(16_666_667);
/// How long to rest when the window cannot be drawn to (minimised).
const SKIPPED_FRAME_REST: Duration = Duration::from_millis(50);
/// How long an idle window waits for an event before it looks at the clock and the sound again (one update).
const IDLE_REST: Duration = Duration::from_nanos(16_666_667);
/// How long a window that waits for the scene thread rests between looks at its messages.
const SETTLE_POLL: Duration = Duration::from_millis(2);
/// How long a run that has to end on an exact picture (a capture or a report was asked for) waits for the scene thread.
const SETTLE_TIMEOUT: Duration = Duration::from_secs(120);

/// What a run did, for the smoke test's report.
#[derive(Debug, Default)]
pub struct RunSummary {
	pub frames_presented: u64,
	pub frames_drawn: u64,
	/// Total time spent putting new pictures together from the canvas, in seconds.
	pub draw_seconds: f64,
	/// The canvases the scene thread drew.
	pub canvases_drawn: u64,
	/// Of those, the canvases drawn whole (the others drew again the part of the held canvas that changed).
	pub whole_canvases_drawn: u64,
	/// With `--check-exact`: the answers compared with the exact picture of their camera, and how many differed in any pixel.
	pub frames_checked: u64,
	pub frames_inexact: u64,
	pub ticks: u64,
	pub window_size: (u32, u32),
	pub zoom: f64,
	/// Where the camera looked at the end: x and y in tiles, and the level.
	pub camera: [f64; 3],
	pub shot: String,
	/// The name of the view that drew.
	pub renderer: String,
	pub adapter: String,
	pub backend: String,
	pub software: bool,
	pub video_driver: String,
	pub surface_format: String,
	pub present_mode: String,
	/// SHA-256 of the RGBA bytes of the captured picture.
	pub captured_rgba_sha256: Option<String>,
	/// The audio mode that was asked for (`off`, `nosound`, ...).
	pub audio_asked: String,
	/// The backend that ran (`Silent`, `Fmod`, ...).
	pub audio_backend: String,
	/// Why the backend is quieter than asked, and other audio notes.
	pub audio_notes: Vec<String>,
	/// Sound banks the backend loaded.
	pub audio_banks_loaded: usize,
}

impl RunSummary {
	/// The report the smoke test reads (`--report`).
	pub fn to_json(&self) -> serde_json::Value {
		serde_json::json!({
			"frames_presented": self.frames_presented,
			"frames_drawn": self.frames_drawn,
			"draw_seconds": self.draw_seconds,
			"canvases_drawn": self.canvases_drawn,
			"whole_canvases_drawn": self.whole_canvases_drawn,
			"frames_checked": self.frames_checked,
			"frames_inexact": self.frames_inexact,
			"ticks": self.ticks,
			"window_size": [self.window_size.0, self.window_size.1],
			"zoom": self.zoom,
			"camera": self.camera,
			"shot": self.shot,
			"renderer": self.renderer,
			"adapter": self.adapter,
			"backend": self.backend,
			"software": self.software,
			"video_driver": self.video_driver,
			"surface_format": self.surface_format,
			"present_mode": self.present_mode,
			"captured_rgba_sha256": self.captured_rgba_sha256,
			"audio_asked": self.audio_asked,
			"audio_backend": self.audio_backend,
			"audio_notes": self.audio_notes,
			"audio_banks_loaded": self.audio_banks_loaded,
		})
	}
}

/// What the picture on the screen was made from, so a step that changes none of it shows nothing new.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ComposedFrom {
	request: u64,
	canvas: u64,
	window: (u32, u32),
}

/// What the loop knows of the scene thread.
struct SceneState {
	/// The newest canvas the scene thread has drawn.
	canvas: Option<Canvas>,
	/// The cameras asked for that no picture was shown for yet, by request number.
	views: HashMap<u64, ViewDescription>,
	/// Requests made so far.
	requested: u64,
	/// The newest request the scene thread has answered, and the canvas that is exact for its camera: the only picture the window
	/// ever shows.
	exact: Option<(u64, Canvas)>,
	last_request: Option<ViewDescription>,
	canvases_drawn: u64,
	whole_canvases_drawn: u64,
	frames_checked: u64,
	frames_inexact: u64,
}

impl SceneState {
	/// Whether the newest camera has been answered: the picture shown is the exact one of the camera the window is at.
	fn is_settled(&self) -> bool {
		self.exact
			.as_ref()
			.is_some_and(|(request, _)| *request >= self.requested)
	}
}

/// Opens the window and runs until it is closed (or the requested number of frames is shown).
pub fn run(options: &Options) -> Result<RunSummary, String> {
	let run_started = Instant::now();
	let mut startup = Stopwatch::start();
	let rules = render_rules(options)?;
	let start = ViewStart::from_scene_file(&options.scene, options.shot.as_deref())?;
	let scene = SceneThread::start(SceneStart {
		install: options.install.clone(),
		rules,
		renderer: options.renderer,
		check_exact: options.check_exact,
		whole_canvases: options.whole_canvases,
		canvas_memory: options.canvas_memory,
	});
	startup.lap("scene file and rules");
	let mut platform = Platform::start().map_err(|e| e.to_string())?;
	let mut window = open_window(&platform, options, LOADING_TITLE).map_err(|e| e.to_string())?;
	startup.lap("window");
	let gpu = open_for_window(window.surface(), &options.adapter)?;
	startup.lap("gpu");
	let painter = choose_painter(options.renderer, &gpu.context).map_err(|e| e.to_string())?;
	painter.measure_gpu_time(options.timing.is_some());
	scene.give_gpu(gpu.context.clone(), painter.clone());
	eprintln!(
		"adapter: {} ({}){}; video driver: {}",
		gpu.context.adapter_name,
		gpu.context.backend,
		if gpu.context.software {
			", software"
		} else {
			""
		},
		platform.video_driver().unwrap_or_default()
	);
	let size = window.pixel_size();
	let mut display = Display::new(
		&gpu.context,
		gpu.surface,
		&gpu.adapter,
		size,
		!options.no_vsync,
	)?;
	startup.lap("swapchain and painter");
	let mut audio = start_audio(options)?;
	startup.lap("audio");
	let mut view = ViewState::new(start.camera, ZoomLevel::nearest(start.zoom))
		.with_pan_speed(options.pan_speed);
	let mut summary = RunSummary {
		shot: start.shot_name.clone(),
		renderer: options.renderer.name().to_owned(),
		adapter: gpu.context.adapter_name.clone(),
		backend: gpu.context.backend.clone(),
		software: gpu.context.software,
		video_driver: platform.video_driver().unwrap_or_default(),
		surface_format: format!("{:?}", display.format()),
		present_mode: format!("{:?}", display.present_mode()),
		audio_asked: audio.report().asked.name().to_owned(),
		audio_backend: format!("{:?}", audio.report().backend),
		audio_notes: audio.report().notes.clone(),
		audio_banks_loaded: audio.report().banks_loaded,
		..RunSummary::default()
	};
	let mut timing = options
		.timing
		.clone()
		.map(|path| TimingLog::new(path, run_started, startup.into_laps()));
	let mut ticks = TickDriver::for_client();
	let mut state = SceneState {
		canvas: None,
		views: HashMap::new(),
		requested: 0,
		exact: None,
		last_request: None,
		canvases_drawn: 0,
		whole_canvases_drawn: 0,
		frames_checked: 0,
		frames_inexact: 0,
	};
	let mut composed: Option<ComposedFrom> = None;
	let mut last_frame = Instant::now();
	let mut quit_requested = false;
	let mut needs_showing = true;
	let mut exit_wait_started: Option<Instant> = None;
	loop {
		let frame_started = Instant::now();
		let mut watch = Stopwatch::start();
		let settling = !state.is_settled();
		let events = if !needs_showing && !view.is_moving() && !options.shows_every_pass() {
			platform.wait_events(if settling { SETTLE_POLL } else { IDLE_REST })
		} else {
			platform.poll_events()
		};
		watch.lap(WAIT_STEP);
		quit_requested |= read_events(events, &mut view, &mut audio, &mut needs_showing);
		let elapsed = frame_started.duration_since(last_frame);
		let due = ticks.advance(elapsed);
		last_frame = frame_started;
		view.advance(due.ticks);
		update_audio(&mut audio, &view, elapsed);
		display.resize(window.pixel_size());
		watch.lap("input and sound");
		let description = describe(&view, &start, display.size());
		if state.last_request.as_ref() != Some(&description) {
			state.requested += 1;
			state.views.insert(state.requested, description);
			scene.request(description, state.requested);
			state.last_request = Some(description);
		}
		take_scene_messages(&scene, &mut state, timing.as_mut())?;
		watch.lap("scene messages");
		let composing = Instant::now();
		let drew = compose(&painter, &mut state, &rules, &mut display, &mut composed);
		if drew {
			summary.draw_seconds += composing.elapsed().as_secs_f64();
			summary.frames_drawn += 1;
			needs_showing = true;
			watch.lap("compose");
			if timing.is_some() {
				gpu.context.wait_until_idle();
				watch.lap("gpu finish");
				if let Some(nanoseconds) = painter.last_gpu_nanoseconds() {
					watch.absorb_lap(Lap {
						name: "gpu final pass",
						duration: Duration::from_nanos(nanoseconds),
					});
				}
			}
		}
		let wants_exit =
			quit_requested || reaches_frame_limit(options, summary.frames_presented + 1);
		let must_settle = options.capture_or_report() || options.shows_every_pass();
		let exit_now = wants_exit
			&& (!must_settle || state.is_settled() || gave_up_waiting(&mut exit_wait_started));
		if drew && summary.frames_drawn == 1 {
			window.set_title(&format!("{WINDOW_TITLE}: {}", start.shot_name));
		}
		if composed.is_none() && needs_showing && !options.shows_every_pass() {
			if let Presented::Shown(_) = display.present_loading()? {
				needs_showing = false;
			}
			watch.lap("present loading");
		}
		let showable = composed.is_some() || !options.shows_every_pass();
		if showable && (needs_showing || exit_now || options.shows_every_pass()) {
			match display.present(exit_now && options.capture_or_report())? {
				Presented::Shown(captured) => {
					summary.frames_presented += 1;
					needs_showing = false;
					if let Some(captured) = captured {
						handle_capture(options, &captured, &mut summary)?;
					}
				}
				Presented::Skipped => std::thread::sleep(SKIPPED_FRAME_REST),
			}
			watch.lap("present");
		}
		if let Some(log) = timing.as_mut() {
			log.pass(frame_started, watch.into_laps(), drew);
		}
		if exit_now && !needs_showing {
			break;
		}
		if !display.is_paced_by_display() && (drew || view.is_moving()) {
			hold_frame_rate(frame_started);
		}
	}
	if let Some(log) = &timing {
		log.write()?;
	}
	summary.ticks = ticks.total_ticks();
	summary.window_size = display.size();
	summary.zoom = view.zoom_factor();
	summary.canvases_drawn = state.canvases_drawn;
	summary.whole_canvases_drawn = state.whole_canvases_drawn;
	summary.frames_checked = state.frames_checked;
	summary.frames_inexact = state.frames_inexact;
	let at = view.position();
	summary.camera = [at.x, at.y, at.level];
	Ok(summary)
}

/// What the scene thread must draw for the camera.
fn describe(view: &ViewState, start: &ViewStart, window: (u32, u32)) -> ViewDescription {
	ViewDescription {
		player: 0,
		camera: view.position(),
		facing: start.facing,
		zoom: view.zoom_factor(),
		target_size: window,
		lighting: start.lighting,
	}
}

/// Takes what the scene thread has said: new canvases and confirmations.
fn take_scene_messages(
	scene: &SceneThread,
	state: &mut SceneState,
	mut timing: Option<&mut TimingLog>,
) -> Result<(), String> {
	for message in scene.messages() {
		match message {
			SceneMessage::Loaded(steps) => {
				if let Some(log) = timing.as_mut() {
					log.scene_loaded(steps);
				}
			}
			SceneMessage::Canvas {
				canvas,
				request,
				steps,
				answer,
				check_steps,
			} => {
				state.canvases_drawn += 1;
				state.whole_canvases_drawn += u64::from(canvas.whole);
				state.exact = Some((request, canvas.clone()));
				state.canvas = Some(canvas);
				if let Some(log) = timing.as_mut() {
					log.canvas_built(steps, answer, check_steps);
				}
			}
			SceneMessage::Verified {
				request,
				check,
				steps,
			} => {
				if let Some(canvas) = state.canvas.clone() {
					state.exact = Some((request, canvas));
				}
				if let Some(log) = timing.as_mut() {
					log.canvas_checked(check, steps);
				}
			}
			SceneMessage::Checked { differing, .. } => {
				state.frames_checked += 1;
				state.frames_inexact += u64::from(differing > 0);
			}
			SceneMessage::Failed(message) => return Err(message),
		}
	}
	Ok(())
}

/// Puts the window's part of the canvas that is exact for the newest answered camera through the final pass into the picture
/// texture, unless that is what is shown already. True when it did. Only exact pictures are ever composed.
fn compose(
	painter: &Arc<dyn WorldPainter>,
	state: &mut SceneState,
	rules: &RenderRules,
	display: &mut Display<'_>,
	composed: &mut Option<ComposedFrom>,
) -> bool {
	let Some((request, canvas)) = &state.exact else {
		return false;
	};
	let Some(description) = state.views.get(request) else {
		return false;
	};
	let window = display.size();
	let picture = description.picture_area();
	if description.target_size != window || !canvas.area.contains(&picture) {
		return false;
	}
	let from = ComposedFrom {
		request: *request,
		canvas: canvas.number,
		window,
	};
	if *composed == Some(from) {
		return false;
	}
	painter.show(
		&canvas.texture,
		(
			(picture.left - canvas.area.left) as u32,
			(picture.top - canvas.area.top) as u32,
		),
		(picture.width as u32, picture.height as u32),
		window,
		rules,
		display.picture_target(),
	);
	*composed = Some(from);
	let shown = *request;
	state.views.retain(|number, _| *number >= shown);
	true
}

/// True once a run that waits for the scene thread has waited [`SETTLE_TIMEOUT`].
fn gave_up_waiting(started: &mut Option<Instant>) -> bool {
	started.get_or_insert_with(Instant::now).elapsed() > SETTLE_TIMEOUT
}

/// Chooses and starts the sound from the settings file, the `--set` pairs and `PZR_AUDIO`. Silent unless they say otherwise.
fn start_audio(options: &Options) -> Result<ClientAudio, String> {
	let file_text = match &options.settings_file {
		Some(path) => Some(
			std::fs::read_to_string(path)
				.map_err(|e| format!("cannot read {}: {e}", path.display()))?,
		),
		None => None,
	};
	let choice = audio_choice(
		file_text.as_deref(),
		&options.settings,
		audio_variable().as_deref(),
		&options.install,
	)?;
	let audio = ClientAudio::start(&choice, &options.install);
	for note in &audio.report().notes {
		eprintln!("audio: {note}");
	}
	eprintln!(
		"audio: asked {}, running {:?}",
		audio.report().asked.name(),
		audio.report().backend
	);
	Ok(audio)
}

/// The sound's work for one frame: the listener of the first player sits at the camera, and the backend gets the time.
fn update_audio(audio: &mut ClientAudio, view: &ViewState, elapsed: Duration) {
	let at = view.position();
	audio.set_listener(
		LocalPlayerId::FIRST,
		Pose::at(at.x as f32, at.y as f32, at.level as f32),
	);
	audio.update(elapsed);
}

/// Hands the events to the view; the sound pauses while the window has no focus. True when one of them asks to quit.
/// `needs_showing` is set when the window must be put on again (it was uncovered).
fn read_events(
	events: Vec<InputEvent>,
	view: &mut ViewState,
	audio: &mut ClientAudio,
	needs_showing: &mut bool,
) -> bool {
	let mut quit = false;
	for event in events {
		quit |= wants_to_quit(&event);
		match event.kind {
			InputKind::FocusLost => audio.focus_lost(),
			InputKind::FocusGained => audio.focus_gained(),
			InputKind::Exposed => *needs_showing = true,
			_ => {}
		}
		view.handle(&event);
	}
	quit
}

fn reaches_frame_limit(options: &Options, frames_shown_after_this: u64) -> bool {
	options.frames > 0 && frames_shown_after_this >= options.frames
}

fn open_window(
	platform: &Platform,
	options: &Options,
	shot: &str,
) -> Result<Window, PlatformError> {
	platform.open_window(&WindowOptions {
		title: format!("{WINDOW_TITLE}: {shot}"),
		width: options.size.0,
		height: options.size.1,
		resizable: options.resizable,
	})
}

fn wants_to_quit(event: &InputEvent) -> bool {
	matches!(
		&event.kind,
		InputKind::CloseRequested
			| InputKind::Key {
				key: Key::Escape,
				pressed: true,
				repeat: false,
				..
			}
	)
}

fn hold_frame_rate(frame_started: Instant) {
	if let Some(rest) = UNPACED_FRAME.checked_sub(frame_started.elapsed()) {
		std::thread::sleep(rest);
	}
}

fn handle_capture(
	options: &Options,
	captured: &Picture,
	summary: &mut RunSummary,
) -> Result<(), String> {
	summary.captured_rgba_sha256 = Some(sha256_hex(&captured.rgba));
	if let Some(path) = &options.capture {
		write_png_file(path, &captured.to_png()?)?;
	}
	Ok(())
}
