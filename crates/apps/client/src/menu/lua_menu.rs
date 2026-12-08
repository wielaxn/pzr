//! The menu frames from the host of the shipped Lua: one frame of the client's interface per call, and the draw list it made.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pz_audio::MusicMarker;
use pz_camera::ecs::resources::frame::{CameraFrame, CameraMode};
use pz_lua_api::{ClientStart, InterfaceAudio, LiveCamera, LuaHost, ProcessExit, Screen};
use pz_options::{ClientOptionsStore, StockKeyBinding, StockKeyBindings};
use pz_render_shared::types::preview_scene::PreviewScene;
use pz_render_ui::{ElementId, HostInput, InterfaceTextures, PointerMode, UiFrame};
use pz_render_window::logic::live_options::{Pacing, WindowRequest};
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::Play;

use crate::args::ClientRun;
use crate::menu::preview_scenes::PreviewScenes;
use crate::play::client_game::ClientGame;
use crate::record::observation;
use crate::record::recorder::Recorder;
use crate::record::recording::{CameraNumbers, Header};

/// What the menu starts with: the stock's options (the file, then the command line's `option.` pairs) and the cache folder the Lua's files are in.
#[derive(Clone, Debug)]
pub struct MenuOptions {
	/// The client options: the language, the fonts, the controls the options screen shows, and the file it writes.
	pub store: ClientOptionsStore,
	/// The folder the client keeps its files in (the key bindings `Lua/keysB42.ini`, the list of video modes); none: those files do not exist.
	pub cache_dir: Option<PathBuf>,
	/// The render switch `fix-fallback-glyph-font` (Q333): characters the font of a text lacks are drawn with the install's CJK and Thai fonts instead
	/// of as `?`. Off unless the run's profile turns it on.
	pub fallback_glyph_font: bool,
	/// The switch `fix-close-failed-clips` (Q345): the clips a failed `prerender` or `render` left open are closed when it ends, so one broken window
	/// does not blank the rest of the interface. Off unless the run's profile turns it on.
	pub close_failed_clips: bool,
	/// The switch `skip-new-game-intro-wait` (Q348): a new game's click prompt shows as soon as the world is ready. Off unless the run's profile
	/// turns it on.
	pub skip_new_game_intro_wait: bool,
	/// A Lua file of a test harness, run in the client's VM once the interface is booted: it drives the screens with the Lua's own calls and the events
	/// (`OnFETick` in the menu, `OnTickEvenPaused` in a game), where a window run has no hand to click with.
	pub driver_script: Option<PathBuf>,
	/// How many zombies a new game gets in place of the sandbox option `Zombies` the screens set (the command line's `option.sandbox.Zombies=N`; none: the
	/// screens' value stands).
	pub new_game_zombies: Option<u8>,
	/// The seed of the Lua host's random generator; the library's fixed seed unless the program gives another (`with_random_seed`).
	pub random_seed: u64,
	/// The video modes of the display the options screens list (each size once); none: the headless list.
	pub display_modes: Vec<(u32, u32)>,
	/// The window the options file asks for at the start (width, height, full screen) when it is not the window the program opens; the window follows it on the first frame.
	pub start_window: Option<(u32, u32, bool)>,
	/// Debug mode for the whole run (`-debug`): the Lua host answers `getDebug()` with true and reads the stored values of the debug options.
	pub debug_mode: bool,
}

/// The command line word that names the number of zombies of new games: the stock's own name for the sandbox variable.
const ZOMBIES_SETTING: &str = "option.sandbox.Zombies=";

impl Default for MenuOptions {
	fn default() -> Self {
		MenuOptions::from_store(&ClientStart::default().options, None)
	}
}

impl MenuOptions {
	/// The options the store holds now (`option.language=...` of the command line included).
	pub fn from_store(
		store: &ClientOptionsStore,
		cache_dir: Option<PathBuf>,
	) -> MenuOptions {
		MenuOptions {
			store: store.clone(),
			cache_dir,
			fallback_glyph_font: false,
			close_failed_clips: false,
			skip_new_game_intro_wait: false,
			driver_script: None,
			new_game_zombies: None,
			random_seed: ClientStart::default().random_seed,
			display_modes: Vec::new(),
			start_window: None,
			debug_mode: false,
		}
	}

	/// These options with debug mode on or off for the run.
	pub fn with_debug_mode(
		mut self,
		debug_mode: bool,
	) -> MenuOptions {
		self.debug_mode = debug_mode;
		self
	}

	/// These options with the window the options file asks for at the start.
	pub fn with_start_window(
		mut self,
		window: Option<(u32, u32, bool)>,
	) -> MenuOptions {
		self.start_window = window;
		self
	}

	/// These options with the video modes of the display the screens list.
	pub fn with_display_modes(
		mut self,
		modes: Vec<(u32, u32)>,
	) -> MenuOptions {
		self.display_modes = modes;
		self
	}

	/// These options with the command line's `option.sandbox.Zombies=N` as the number of zombies a new game gets, whatever the screens set.
	pub fn with_command_line_settings(
		mut self,
		settings: &[String],
	) -> MenuOptions {
		let named =
			settings.iter().rev().find_map(|word| word.trim().strip_prefix(ZOMBIES_SETTING));
		if let Some(count) = named.and_then(|text| text.trim().parse().ok()) {
			self.new_game_zombies = Some(count);
		}
		self
	}

	/// These options with the seed of the Lua host's random generator set.
	pub fn with_random_seed(
		mut self,
		seed: u64,
	) -> MenuOptions {
		self.random_seed = seed;
		self
	}

	/// These options with a harness's driver script set.
	pub fn with_driver_script(
		mut self,
		script: Option<PathBuf>,
	) -> MenuOptions {
		self.driver_script = script;
		self
	}

	/// These options with the switch for closing the clips of failed drawing set.
	pub fn with_close_failed_clips(
		mut self,
		on: bool,
	) -> MenuOptions {
		self.close_failed_clips = on;
		self
	}

	/// These options with the switch for the new game's intro wait set.
	pub fn with_skip_new_game_intro_wait(
		mut self,
		on: bool,
	) -> MenuOptions {
		self.skip_new_game_intro_wait = on;
		self
	}

	/// These options with the switch for the fallback glyph fonts set.
	pub fn with_fallback_glyph_font(
		mut self,
		on: bool,
	) -> MenuOptions {
		self.fallback_glyph_font = on;
		self
	}

	/// The option `language`.
	pub fn language(&self) -> &str {
		self.store.value("language").unwrap_or_default()
	}

	/// The option `fontSize`.
	pub fn font_size(&self) -> u32 {
		self.store.value("fontSize").and_then(|text| text.parse().ok()).unwrap_or(0)
	}

	/// The option `enableDyslexicFont`.
	pub fn dyslexic_font(&self) -> bool {
		self.store.value("enableDyslexicFont") == Some("true")
	}

	/// The option `lockCursorToWindow`: the pointer is kept in the window and drawn by the engine.
	pub fn lock_cursor(&self) -> bool {
		self.store.value("lockCursorToWindow") == Some("true")
	}
}

/// The window size `pz-client` opens when `--window` names none.
pub const DEFAULT_WINDOW: (u32, u32) = (1280, 720);

/// The window the options file asks for (`width`, `height`, `fullScreen`) when the program was not told a window of its own and the file asks for another than the one it opens;
/// a start with no options file opens the default window.
pub fn start_window_asked(
	store: &ClientOptionsStore,
	window: (u32, u32),
) -> Option<(u32, u32, bool)> {
	if window != DEFAULT_WINDOW || !store.read_from_file() {
		return None;
	}
	let size = |name: &str| {
		store.value(name).and_then(|text| text.parse::<u32>().ok()).filter(|pixels| *pixels > 0)
	};
	let (width, height) = (size("width")?, size("height")?);
	let full_screen = store.value("fullScreen") == Some("true");
	((width, height) != window || full_screen).then_some((width, height, full_screen))
}

/// The shipped interface Lua booted to the main menu, run frame by frame.
pub struct LuaMenu {
	host: LuaHost,
	textures: Arc<InterfaceTextures>,
	/// The first lines of the callback errors already told on the terminal: a button the Lua wires to a call the engine does not have yet fails the
	/// same way at every click, and it is told once.
	told_errors: HashSet<String>,
	/// The sound of the menu; none for a run that makes none (tests, the picture probes).
	audio: Option<InterfaceAudio>,
	/// How the process must end, once the Lua asked for it (spec/ui/boot-and-flow.md B24).
	exit: Option<ProcessExit>,
	/// What a game started from the menu is made with; none: the game screen runs without a world, as the machine's own events.
	game_run: Option<ClientRun>,
	/// The game behind the interface, from the click that ends the loading screen until the game is left.
	game: Option<ClientGame>,
	/// The game could not be started (told once); the screen is the machine's own until the game is left.
	game_failed: bool,
	/// The errors the Lua's event listeners raised in the frames, as `event: message`, in the order raised.
	event_errors: Vec<String>,
	/// The harness's driver script, run again in each new Lua world.
	driver_script: Option<PathBuf>,
	/// The scenes of the interface's model previews.
	previews: PreviewScenes,
	/// The time of the last frame, in milliseconds.
	last_frame_ms: f64,
	/// The revision of the client options the window and the game last followed (`MenuFrames::take_changed_options`).
	followed_revision: u64,
	/// The key bindings of the interface's table the window and the game last followed (`MenuFrames::take_changed_key_bindings`).
	followed_keys: Vec<StockKeyBinding>,
	/// The input recorder, when the run is recorded (`pzr record`); none otherwise.
	recorder: Option<Recorder>,
}

impl LuaMenu {
	/// Boots the client role of the Lua host on `install` for a window of `window` pixels and enters the main menu.
	pub fn boot(
		install: &Path,
		window: (u32, u32),
		options: &MenuOptions,
	) -> Result<LuaMenu, String> {
		let mut start = ClientStart::default().with_options(options.store.clone());
		start.resolution.new_width = window.0;
		start.resolution.new_height = window.1;
		start.cache_dir.clone_from(&options.cache_dir);
		start.fallback_glyph_font = options.fallback_glyph_font;
		start.close_failed_clips = options.close_failed_clips;
		start.skip_new_game_intro_wait = options.skip_new_game_intro_wait;
		start.new_game_zombies = options.new_game_zombies;
		start.random_seed = options.random_seed;
		start.display_modes.clone_from(&options.display_modes);
		start.debug_mode = options.debug_mode;
		let host = LuaHost::boot_client(install, None, &start)?;
		host.client().input.lock_cursor.set(options.lock_cursor());
		host.client().window_request.set(options.start_window);
		run_driver_script(&host, options.driver_script.as_deref())?;
		let textures = host.textures();
		Ok(LuaMenu {
			host,
			textures,
			told_errors: HashSet::new(),
			audio: None,
			exit: None,
			game_run: None,
			game: None,
			game_failed: false,
			event_errors: Vec::new(),
			driver_script: options.driver_script.clone(),
			previews: PreviewScenes::new(install),
			last_frame_ms: 0.0,
			followed_revision: 0,
			followed_keys: Vec::new(),
			recorder: None,
		})
	}

	/// Lets the menu start the game of the loading screen's world: with `run`, the click that ends the loading screen enters the game and the world is
	/// simulated and shown behind the interface (spec/sim/live-start.md LS21 to LS25).
	pub fn with_game(
		mut self,
		run: ClientRun,
	) -> LuaMenu {
		self.game_run = Some(run);
		self
	}

	// pzr:ext D1558 a run can be recorded: every event the interface and the game are given, with the frame's time, is written to a file under the cache folder
	/// Starts recording this run into `folder`: the start state of `cache_dir`, the header, then each frame.
	pub fn record_to(
		&mut self,
		folder: &Path,
		cache_dir: &Path,
		header: &Header,
	) -> Result<(), String> {
		self.recorder = Some(Recorder::start(folder, cache_dir, header, self.driver_script.as_deref())?);
		self.host.with_input(|input| input.start_event_log());
		Ok(())
	}

	/// Where the recording of this run is, when there is one.
	pub fn recording_folder(&self) -> Option<PathBuf> {
		self.recorder.as_ref().map(|recorder| recorder.folder().to_owned())
	}

	/// Writes the last frame of the recording and closes it.
	pub fn finish_recording(&mut self) {
		let plays = self.game.as_mut().map(ClientGame::take_play_log).unwrap_or_default();
		if let Some(mut recorder) = self.recorder.take() {
			recorder.finish(plays);
		}
	}

	/// What the loot page shows now and what the rule says it should, with the player's place and facing (`record::observation`); read by the recorder and the replay at the same moment of a frame.
	pub fn observe(&self) -> String {
		let place = self.game.as_ref().and_then(ClientGame::player_at).map(|at| (at.x, at.y, at.level as i32));
		observation::observe(&self.host, place)
	}

	/// The Lua host the menu runs, for a test or a probe that reads what the Lua did.
	pub fn host(&self) -> &LuaHost {
		&self.host
	}

	/// The errors the Lua's event listeners raised in the frames of the menu and the game screen, as `event: message`.
	pub fn event_errors(&self) -> &[String] {
		&self.event_errors
	}

	/// The game being played, for a test that looks into its world.
	pub fn current_game(&self) -> Option<&ClientGame> {
		self.game.as_ref()
	}

	/// The game being played, for a test that changes its world.
	pub fn current_game_mut(&mut self) -> Option<&mut ClientGame> {
		self.game.as_mut()
	}

	/// Gives the menu its sound: the Lua plays through the audio's backend from its sound table, and each frame ends with the audio's step.
	pub fn attach_audio(
		&mut self,
		audio: InterfaceAudio,
	) {
		self.host.use_sound(audio.lua_backend(), audio.sound_table());
		self.audio = Some(audio);
	}

	/// Writes a scenario step into the audio call trace, when one runs: the name and the frame the menu is at.
	pub fn trace_mark(
		&mut self,
		name: &str,
		game_frame: u64,
	) {
		if let Some(audio) = &mut self.audio {
			audio.trace_mark(name, game_frame);
		}
	}

	/// The timeline markers the music event passed since the last call: the title screen's lightning follows the `Lightning` one
	/// (spec/audio/ui.md UA6).
	pub fn take_music_markers(&self) -> Vec<MusicMarker> {
		self.host.sound().map(|sound| sound.take_music_markers()).unwrap_or_default()
	}

	/// Tells on the terminal each kind of callback error the first time it is raised, and each kind of error the game's listeners raised.
	fn tell_new_errors(&mut self) {
		let game_errors =
			self.game.as_mut().map(ClientGame::take_new_lua_errors).unwrap_or_default();
		for error in self.host.callback_errors().into_iter().chain(game_errors) {
			let first_line = error.lines().next().unwrap_or_default().to_owned();
			if self.told_errors.insert(first_line.clone()) {
				eprintln!("menu: the Lua raised an error in {first_line}");
			}
		}
	}

	/// How the process must end: set once the Lua quit.
	pub fn exit_requested(&self) -> Option<ProcessExit> {
		self.exit
	}

	/// Carries out what a frame's report asked: the process ends, or the game is torn down and the Lua world is made again (spec/ui/boot-and-flow.md B14b,
	/// B25).
	fn follow_report(
		&mut self,
		report: pz_lua_api::FrameReport,
	) -> Result<(), String> {
		self.exit = self.exit.or(report.exit);
		self.event_errors.extend(
			report.event_errors.iter().map(|error| format!("{}: {}", error.event, error.message)),
		);
		if let Some(kind) = report.reset {
			self.end_game();
			self.host.reset_lua(kind)?;
			pz_allocator::release_free_memory();
			run_driver_script(&self.host, self.driver_script.as_deref())?;
			self.textures = self.host.textures();
		}
		Ok(())
	}

	/// Starts the game when the machine has entered the game screen: the world the loading screen built is taken into a session and the played character
	/// is made at the start place. A game that cannot start is told once.
	fn start_game_when_entered(&mut self) {
		let in_game = self.host.screen() == Screen::InGame;
		if !in_game {
			self.game_failed = false;
			return;
		}
		let (Some(run), None, false) = (&self.game_run, &self.game, self.game_failed) else {
			return;
		};
		// the game reads the options as the screens left them, not as the file was when the program started
		let mut run = run.clone();
		run.options.client = self.host.client().options.borrow().store().clone();
		match ClientGame::start(&run, &self.host) {
			Ok(mut game) => {
				if self.recorder.is_some() {
					game.start_play_log();
				}
				self.game = Some(game);
				pz_allocator::release_free_memory();
			}
			Err(why) => {
				self.game_failed = true;
				eprintln!("menu: the game could not be started: {why}");
			}
		}
	}

	/// The game is over: its world is torn down.
	fn end_game(&mut self) {
		self.game = None;
		self.game_failed = false;
	}

	/// Runs Lua in the client's VM (a test or a probe sets a scene up with it).
	pub fn run_lua(
		&self,
		chunk: &str,
	) {
		self.host.lua().exec(chunk, "=menu-lua").expect("the chunk runs");
	}

	/// The text of the first result of a chunk.
	pub fn lua_text(
		&self,
		chunk: &str,
	) -> String {
		let values = self.host.lua().eval(chunk, "=menu-lua").expect("the chunk runs");
		values.first().and_then(|v| v.as_text()).unwrap_or_default()
	}

	/// What the Lua's callbacks raised, for the end of a run.
	pub fn callback_errors(&self) -> Vec<String> {
		self.host.callback_errors()
	}
}

impl MenuFrames for LuaMenu {
	fn frame(
		&mut self,
		now_ms: f64,
		window: (u32, u32),
	) -> Result<UiFrame, String> {
		self.last_frame_ms = now_ms;
		self.host.set_display_size(window.0, window.1);
		let lock = self.host.client().options.borrow().flag("lockCursorToWindow");
		self.host.client().input.lock_cursor.set(lock);
		if self.take_music_markers().iter().any(|marker| marker.is_lightning()) {
			self.host.lightning_marker(now_ms);
		}
		let report = self.host.run_frame(now_ms)?;
		self.follow_report(report)?;
		self.start_game_when_entered();
		self.tell_new_errors();
		if let Some(audio) = &mut self.audio {
			audio.frame();
		}
		if self.recorder.is_some() {
			let seen = self.observe();
			if let Some(recorder) = &mut self.recorder {
				recorder.ran(now_ms, window, seen);
			}
		}
		Ok(self.host.take_frame())
	}

	fn textures(&self) -> Arc<InterfaceTextures> {
		self.textures.clone()
	}

	fn with_input(
		&mut self,
		change: &mut dyn FnMut(&mut HostInput),
	) {
		let mut events = Vec::new();
		self.host.with_input(|input| {
			change(input);
			events = input.take_events();
		});
		if self.recorder.is_some() {
			let plays = self.game.as_mut().map(ClientGame::take_play_log).unwrap_or_default();
			if let Some(recorder) = &mut self.recorder {
				recorder.begin_frame(events, plays);
			}
		}
	}

	fn wheel_taken(&self) -> bool {
		self.host.wheel_taken()
	}

	fn pointer_over_interface(&self) -> bool {
		self.host.pointer_over_interface()
	}

	fn share_camera(
		&mut self,
		camera: &CameraFrame,
	) {
		let live = (camera.mode == CameraMode::Stock).then_some(LiveCamera {
			offsets: camera.offsets,
			pan: camera.pan,
			zoom: camera.zoom,
		});
		if let Some(recorder) = &mut self.recorder {
			recorder.camera(CameraNumbers {
				stock: camera.mode == CameraMode::Stock,
				offsets: camera.offsets,
				pan: camera.pan,
				zoom: camera.zoom,
			});
		}
		self.host.share_camera(live);
	}

	fn pointer_mode(&self) -> PointerMode {
		self.host.pointer_mode()
	}

	fn background(&mut self) -> Option<UiFrame> {
		Some(self.host.take_background())
	}

	fn install_folder(&self) -> Option<PathBuf> {
		Some(self.previews.install().to_path_buf())
	}

	fn preview_scenes(
		&mut self,
		frame: &UiFrame,
	) -> Vec<(ElementId, PreviewScene)> {
		self.previews.scenes_of(&self.host, frame, self.last_frame_ms)
	}

	fn wants_to_stop(&self) -> bool {
		self.exit.is_some()
	}

	fn game(&mut self) -> Option<&mut dyn Play> {
		self.game.as_mut().map(|game| game as &mut dyn Play)
	}

	fn pacing(&self) -> Option<Pacing> {
		let client = self.host.client();
		let performance = &client.performance;
		let frame_limit = if performance.uncapped.get() {
			0
		} else {
			u32::try_from(performance.frame_rate.get()).unwrap_or(0)
		};
		Some(Pacing {
			vsync: client.options.borrow().flag("vsync"),
			frame_limit,
		})
	}

	fn take_window_request(&mut self) -> Option<WindowRequest> {
		let client = self.host.client();
		let (width, height, full_screen) = client.window_request.take()?;
		Some(WindowRequest {
			width,
			height,
			full_screen,
			borderless: client.options.borrow().flag("borderless"),
		})
	}

	fn pauses_without_focus(&self) -> bool {
		self.host.client().options.borrow().flag("focusloss")
	}

	fn take_changed_key_bindings(&mut self) -> Option<StockKeyBindings> {
		let table = self.host.client().input.bindings.borrow();
		let now: Vec<StockKeyBinding> = table
			.iter()
			.map(|binding| StockKeyBinding {
				name: binding.name.clone(),
				key: u32::try_from(binding.key).unwrap_or(0),
				alt_key: u32::try_from(binding.alt_key).unwrap_or(0),
				shift: binding.shift,
				ctrl: binding.ctrl,
				alt: binding.alt,
			})
			.collect();
		if now == self.followed_keys {
			return None;
		}
		self.followed_keys.clone_from(&now);
		Some(StockKeyBindings::from_bindings(now))
	}

	fn take_changed_options(&mut self) -> Option<ClientOptionsStore> {
		let options = self.host.client().options.borrow();
		if options.revision() == self.followed_revision {
			return None;
		}
		self.followed_revision = options.revision();
		Some(options.store().clone())
	}
}

/// Runs the harness's driver script in the client's VM, when there is one.
fn run_driver_script(
	host: &LuaHost,
	script: Option<&Path>,
) -> Result<(), String> {
	let Some(path) = script else {
		return Ok(());
	};
	let text = std::fs::read_to_string(path)
		.map_err(|why| format!("cannot read the driver script {}: {why}", path.display()))?;
	host.lua()
		.exec(&text, "=menu-driver")
		.map_err(|why| format!("the driver script {} failed: {why}", path.display()))
}
