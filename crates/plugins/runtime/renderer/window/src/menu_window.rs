//! The window that shows the interface and nothing else: the dev mode `pz-client --menu`. It boots no game state: each pass asks a source for
//! the draw list of one interface frame, paints it with the interface painter onto the window's picture and presents it. The mouse and the
//! keys are not routed to the interface yet (interface step U4); this is only a way to see the menu the shipped Lua draws.

use std::sync::Arc;
use std::time::{Duration, Instant};

use pz_entities::{App, Runner};
use pz_platform::{
	LoopControl, PrimaryWindow, PumpMode, ResourcePumpMode, SdlBackend, Window, WindowPlugin,
	WindowResolution,
};
use pz_render_ui::{Background, HostInput, InterfaceTextures, PointerMode, UiFrame, UiPainter};
use pz_stages::FrameStage;

use crate::display::{Display, Presented};
use crate::logic::options::Options;
use crate::logic::summary::{RunSummary, WINDOW_TITLE, handle_capture, rest_pass};
use crate::menu_input::InputFeed;
use crate::window_gpu::open_for_window;

/// The title of the window while the menu shows.
const MENU_TITLE: &str = "menu";
/// What is under the interface frame: black, as the screen is before anything is drawn.
// pzr:dev D184 the menu is painted over black; the stock draws its own background picture or video behind the interface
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
}

/// Opens the window and shows the frames of `menu` until the window is closed, or `options.frames` frames are shown; the last frame is written
/// where `options.capture` says.
// pzr:dev D183 a dev window mode that shows only the main menu: no game state
pub fn run_menu(
	options: &Options,
	menu: &mut dyn MenuFrames,
) -> Result<RunSummary, String> {
	let (mut runner, window) = open_frame_app(options)?;
	let surface = runner
		.resources
		.read::<SdlBackend>()
		.and_then(|backend| backend.platform().surface(window))
		.ok_or("the window has no surface")?;
	let gpu = open_for_window(surface, &options.adapter)?;
	let size = pixel_size(&runner, window);
	let mut display =
		Display::new(&gpu.context, gpu.surface, &gpu.adapter, size, !options.no_vsync)?;
	let mut painter = UiPainter::new(&gpu.context);
	let textures = menu.textures();
	let mut summary = RunSummary {
		renderer: "interface painter".to_owned(),
		adapter: gpu.context.adapter_name.clone(),
		backend: gpu.context.backend.clone(),
		software: gpu.context.software,
		surface_format: format!("{:?}", display.format()),
		present_mode: format!("{:?}", display.present_mode()),
		..RunSummary::default()
	};
	let started = Instant::now();
	let mut feed = InputFeed::default();
	loop {
		let frame_started = Instant::now();
		runner.tick();
		let (stop, failure) = runner
			.resources
			.read::<LoopControl>()
			.map(|control| (control.stop_requested, control.failure.clone()))
			.unwrap_or_default();
		if let Some(reason) = failure {
			return Err(reason);
		}
		display.resize(pixel_size(&runner, window));
		menu.with_input(&mut |input| feed.feed(&runner.resources, input));
		show_pointer(&mut runner, window, menu.pointer_mode());
		let now_ms = started.elapsed().as_secs_f64() * 1000.0;
		let frame = menu.frame(now_ms, display.size())?;
		let target = display.picture_target().create_view(&Default::default());
		painter.paint(&frame, &textures, &target, display.size(), Background::Clear(BACKGROUND));
		let last = stop || (options.frames > 0 && summary.frames_presented + 1 >= options.frames);
		let capture = last && options.capture_or_report();
		match display.present(capture)? {
			Presented::Shown(captured) => {
				summary.frames_presented += 1;
				summary.frames_drawn += 1;
				if let Some(picture) = captured {
					handle_capture(options, &picture, &mut summary)?;
				}
			}
			Presented::Skipped => std::thread::sleep(SKIPPED_FRAME_REST),
		}
		if last {
			break;
		}
		rest_pass(options.fps_limit, true, frame_started);
	}
	summary.window_size = display.size();
	Ok(summary)
}

// pzr:dev D203 the captured pointer mode hides the window's pointer and the engine draws its own, but the system pointer is not confined to the window
/// Shows or hides the operating system's pointer over the window: it is shown only in the shown mode (the engine draws the pointer itself when
/// it is captured, spec/ui/widgets-java.md V11).
fn show_pointer(
	runner: &mut Runner,
	window: pz_entities::hecs::Entity,
	mode: PointerMode,
) {
	let visible = pz_render_ui::os_pointer_visible(mode);
	if let Ok(config) = runner.world.query_one_mut::<&mut Window>(window) {
		config.cursor_visible = visible;
	}
}

/// How long to rest when the window cannot be drawn to (minimised): the loop tries again.
const SKIPPED_FRAME_REST: Duration = Duration::from_millis(16);

/// The frame app with the window and input plugins, the window made and the first frame run so the real window exists.
fn open_frame_app(options: &Options) -> Result<(Runner, pz_entities::hecs::Entity), String> {
	let mut app = App::new(&FrameStage::ALL);
	app.resources.insert(SdlBackend::start().map_err(|e| e.to_string())?);
	app.add_plugin(pz_input::InputPlugin);
	app.add_plugin(WindowPlugin);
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

fn pixel_size(
	runner: &Runner,
	window: pz_entities::hecs::Entity,
) -> (u32, u32) {
	runner
		.resources
		.read::<SdlBackend>()
		.and_then(|backend| backend.platform().pixel_size(window))
		.unwrap_or((0, 0))
}
