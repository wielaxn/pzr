//! The menu frames from the host of the shipped Lua: one frame of the client's interface per call, and the draw list it made.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use pz_audio::MusicMarker;
use pz_lua_api::{ClientStart, InterfaceAudio, LuaHost, ProcessExit, Screen};
use pz_options::ClientOptionsStore;
use pz_render_shared::types::preview_scene::PreviewScene;
use pz_render_ui::{ElementId, HostInput, InterfaceTextures, PointerMode, UiFrame};
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::Play;

use crate::args::ClientRun;
use crate::menu::preview_scenes::PreviewScenes;
use crate::play::client_game::ClientGame;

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
	/// A Lua file of a test harness, run in the client's VM once the interface is booted: it drives the screens with the Lua's own calls and the events
	/// (`OnFETick` in the menu, `OnTickEvenPaused` in a game), where a window run has no hand to click with.
	pub driver_script: Option<PathBuf>,
	/// How many zombies a new game gets when the screens leave the sandbox option `Zombies` alone (6 is none; none here: the option stays as it is).
	pub new_game_zombies: Option<u8>,
	/// The seed of the Lua host's random generator; the library's fixed seed unless the program gives another (`with_random_seed`).
	pub random_seed: u64,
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
			driver_script: None,
			new_game_zombies: ClientStart::default().new_game_zombies,
			random_seed: ClientStart::default().random_seed,
		}
	}

	/// These options with the command line's `option.sandbox.Zombies=N` as the number of zombies a new game gets when the screens leave the option alone: the
	/// way to play with zombies while the program's default is none.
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
		start.new_game_zombies = options.new_game_zombies;
		start.random_seed = options.random_seed;
		let host = LuaHost::boot_client(install, None, &start)?;
		host.client().input.lock_cursor.set(options.lock_cursor());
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
		match ClientGame::start(run, &self.host) {
			Ok(game) => {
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
		Ok(self.host.take_frame())
	}

	fn textures(&self) -> Arc<InterfaceTextures> {
		self.textures.clone()
	}

	fn with_input(
		&mut self,
		change: &mut dyn FnMut(&mut HostInput),
	) {
		self.host.with_input(|input| change(input));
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
