//! The command line of the client, read with `clap`, and what it is turned into: the plain options the window runner takes, and the
//! client's own choices (which game to play beside the window).
//!
//! The flags keep their names and defaults (the harness scripts pass them); some start a game.

use std::net::SocketAddrV4;
use std::path::{Path, PathBuf};

use crate::play::look_choice::LookChoice;
use crate::play::player_look::DEFAULT_OUTFIT;
use clap::Parser;
use pz_audio::UserVolumes;
use pz_camera::ecs::resources::options::CameraOptions;
use pz_camera::logic::camera::PAN_PIXELS_PER_SECOND;
use pz_core::local_config::{cache_dir, oracle_install};
use pz_options::{
	AimMarkerOptions, ControlOptions, LightingOptions, LoadedOptions, OptionFiles, SoundOptions,
	ZoomOptions, load_options, parse_option_overrides,
};
use pz_render_shared::gpu::CanvasMemory;
use pz_render_window::logic::engine_settings::{client_settings, key_bindings};
use pz_render_window::logic::options::{AdapterChoice, DEFAULT_SCENE, Options, scene_path};
use pz_render_window::logic::renderer_kind::RendererKind;

use crate::logic::mode::{Mode, parse_address};

/// The account name of `--connect` when `--user` names none.
pub const DEFAULT_USER: &str = "pzr-player";
/// The password of `--connect` when `--password` names none.
pub const DEFAULT_PASSWORD: &str = "pzr";

/// The world in a window; with `--single-player` or `--connect`, a game to play in it.
///
/// Sound is on by default (audio.mode = auto: the install's FMOD, else the fallback, else none). `--no-sound` or the environment variable
/// PZR_AUDIO=nosound turn it off for a run, and every tool, test and agent run must use one of them. Keys: W A S D or the arrow keys pan (or walk the player), hold the
/// left mouse button and move to drag, the wheel or = and - zoom, R or Home resets the view, Escape quits.
/// While a character is played the camera is the stock camera: it follows the character, the aim input (left control or the right mouse button) pans toward the mouse near the window's edge, and the zoom walks to its level.
#[derive(Parser, Debug)]
#[command(name = "pz-client", version)]
pub struct Args {
	/// Scene file: a name of tools/oracle/screen_scenes/, or a path
	#[arg(long, value_name = "NAME_OR_PATH", default_value = DEFAULT_SCENE)]
	scene: String,
	/// The shot of the scene to start from (default: the first)
	#[arg(long, value_name = "NAME")]
	shot: Option<String>,
	/// The game install to read (default: [install] oracle of .local/config.toml)
	#[arg(long, value_name = "DIR")]
	install: Option<PathBuf>,
	/// Window size in pixels
	#[arg(long, value_name = "WIDTHxHEIGHT", value_parser = parse_size, default_value = "1280x720")]
	size: (u32, u32),
	/// Draw on a software Vulkan implementation only
	#[arg(long)]
	software: bool,
	/// Draw on the GPU whose name contains TEXT
	#[arg(long, value_name = "TEXT")]
	adapter_name: Option<String>,
	/// The view that draws: vanilla (default) or enhanced (needs a build with --features enhanced)
	#[arg(long, value_name = "NAME", value_parser = RendererKind::parse, default_value = "vanilla")]
	renderer: RendererKind,
	/// Do not wait for the display's refresh (the frame rate is then held only by --fps-limit)
	#[arg(long)]
	no_vsync: bool,
	/// The most frames a second (0: none; with vertical sync the display's rate decides, without it the loop runs as fast as the
	/// pictures come)
	#[arg(long, value_name = "N", default_value_t = 0)]
	fps_limit: u32,
	/// The window cannot be resized
	#[arg(long)]
	fixed_size: bool,
	/// Exit after N presented frames (smoke test)
	#[arg(long, value_name = "N", default_value_t = 0)]
	frames: u64,
	/// Write the picture of the last frame (the Nth, or the one before the window closes)
	#[arg(long, value_name = "FILE.png")]
	capture: Option<PathBuf>,
	/// Write a JSON report of the run when it ends
	#[arg(long, value_name = "FILE.json")]
	report: Option<PathBuf>,
	/// How fast a held key pans, in screen pixels a second
	#[arg(long, value_name = "PIXELS", default_value_t = PAN_PIXELS_PER_SECOND)]
	pan_speed: f64,
	/// The zoom levels as percentages, `;` between them (`50;75;125;150;175;200` is a fresh install's list); 100 is always added. Default:
	/// all ten levels, 25 to 250
	#[arg(long, value_name = "LIST")]
	zoom_levels: Option<String>,
	/// Switch the zoom off: it stays at 1.0
	#[arg(long)]
	no_zoom: bool,
	/// Let the camera pick the zoom: zoomed in indoors, zoomed out outdoors
	#[arg(long)]
	auto_zoom: bool,
	/// Switch the pan toward the mouse while aiming off (the aim input is the left control key or the right mouse button)
	#[arg(long)]
	no_aim_pan: bool,
	/// Compare every picture shown with the exact picture of its camera, count the differences (slow, for tests)
	#[arg(long)]
	check_exact: bool,
	/// Draw every canvas whole, never only the part of the held one that changed (slower, for measuring)
	#[arg(long)]
	whole_canvases: bool,
	/// auto (default: from the GPU's texture limit and free video memory), full (8192 atlas, half a window of margin) or reduced (4096
	/// atlas, a quarter window); the picture is the same
	#[arg(long, value_name = "MODE", value_parser = CanvasMemory::parse, default_value = "auto")]
	canvas_memory: CanvasMemory,
	/// Write the timing log (start-up steps, the steps of every drawn frame, a summary) when the run ends
	#[arg(long, value_name = "FILE.jsonl")]
	timing: Option<PathBuf>,
	/// Let an idle window rest: with nothing changed on the screen, wait for events and present nothing (default: present every pass,
	/// paced by the display)
	#[arg(long)]
	idle_rest: bool,
	/// Write the frame trace (frame time and camera place of every pass, for measuring smoothness) when the run ends
	#[arg(long, value_name = "FILE.jsonl")]
	frame_trace: Option<PathBuf>,
	/// Read this settings file (pzr-settings.toml)
	#[arg(long, value_name = "FILE")]
	settings: Option<PathBuf>,
	/// The stock game's cache folder: the client options `options.ini` in it, the key bindings `Lua/keysB42.ini`, and
	/// `Server/servertest.ini` and `Server/servertest_SandboxVars.lua` for a single-player game. A file that is not there is the stock's
	/// defaults. Changes are written back only by the options screens (not yet built). Default: `PZR_CACHE_DIR`, else `cache_dir` of the
	/// `[paths]` table of `.local/config.toml`, else no folder and the stock's defaults (the real ~/Zomboid is never read by itself)
	#[arg(long, value_name = "DIR")]
	cache_dir: Option<PathBuf>,
	/// The stock's client options file to read (and to write back), instead of `options.ini` of --cache-dir
	#[arg(long, value_name = "FILE")]
	options: Option<PathBuf>,
	/// A setting for this run; repeatable. The stock game's own options as `option.NAME=VALUE` (`option.toggleToRun=true`,
	/// `option.server.PVP=false`, `option.sandbox.ZombieLore.Toughness=1`: the names of options.ini, the server ini and the sandbox
	/// variables), or the engine's own: any switch by its slug (`fix-zoom-filter=false`, `extra-3d-character=false`,
	/// `toggle-to-sneak=false`), a number (`number.extra-wall-clearance-tiles=0.2`), a key (`key.sneak=X`, `key.run="Left Shift,Right Shift"`),
	/// `audio.mode`, `audio.fmod_dir`, `audio.master_volume`, `profile`, `include`, `exclude`. `--list-settings` prints them all
	#[arg(long = "set", value_name = "KEY=VALUE")]
	settings_pairs: Vec<String>,
	/// The render profile: faithful-cosmetic (default, the cleaner look), faithful (the stock picture, what the parity harnesses force) or
	/// clean; shorthand for --set profile=NAME
	#[arg(long, value_name = "NAME")]
	profile: Option<String>,
	/// Run with no sound: shorthand for --set audio.mode=nosound. Sound is on by default; every tool, test and agent run that starts the
	/// client must pass this or set PZR_AUDIO=nosound
	#[arg(long)]
	no_sound: bool,
	/// Print the credit lines and exit
	#[arg(long)]
	pub credits: bool,
	/// Print every setting in two sections and exit: the stock game's options (the files they come from, their values) and the engine's own
	/// (switches with their kind and value in each profile, numbers, keys), each with a line of what it does
	#[arg(long)]
	pub list_settings: bool,
	/// Play: a world of its own in this process with the player's character; the keys walk it, the camera follows
	#[arg(long, conflicts_with = "connect")]
	single_player: bool,
	/// Dev mode: show the main menu the shipped interface Lua builds, with no game behind it (the mouse and keys do not reach it yet). It is
	/// the drawing step's way to see the menu, not the game's start
	#[arg(long, conflicts_with_all = ["connect", "single_player"])]
	menu: bool,
	/// Play on a server: log in, walk the player the server holds, the camera follows it
	#[arg(long, value_name = "IP:PORT", value_parser = parse_address)]
	connect: Option<SocketAddrV4>,
	/// The account name for --connect
	#[arg(long, value_name = "NAME", default_value = DEFAULT_USER)]
	user: String,
	/// The password for --connect
	#[arg(long, value_name = "TEXT", default_value = DEFAULT_PASSWORD)]
	password: String,
	/// Single-player: the world save folder to read, and to save back to on exit
	#[arg(long, value_name = "DIR")]
	save: Option<PathBuf>,
	/// Single-player: boot the shipped Lua of the install
	#[arg(long)]
	lua: bool,
	/// Single-player: the outfit the player is dressed in (a name of the install's clothing file). The default is `Generic01`, the everyday outfit
	/// of the game's ordinary people, until character creation exists
	#[arg(long, value_name = "NAME", default_value = DEFAULT_OUTFIT, conflicts_with = "no_outfit")]
	outfit: String,
	/// Single-player: draw the player unclothed (the plain skin of the body model)
	#[arg(long)]
	no_outfit: bool,
	// pzr:ext D170 test switches --makeup, --hair and --female choose the character's make-up, hair style and sex; the stock does it in character creation
	/// Single-player, a test switch: wear these make-up items after the outfit (names of the shipped table `MakeUpDefinitions.makeup`, such as
	/// `LipsRed` or `FullFaceClown1`), comma separated; two at one body location leave the last. An unknown name lists the names
	#[arg(long, value_name = "NAME[,NAME...]", value_delimiter = ',', requires = "single_player")]
	makeup: Vec<String>,
	/// Single-player, a test switch: the hair style of the character (a name of the install's list for the body's sex; `Bald` for none)
	#[arg(long, value_name = "NAME", requires = "single_player")]
	hair: Option<String>,
	/// Single-player, a test switch: a woman's body, hair list and outfit entry instead of the fixed man's
	#[arg(long, requires = "single_player")]
	female: bool,
	/// Single-player: do not load the animation data (the action groups and animation sets of the player, 0.1 s) and do not animate the player
	#[arg(long)]
	no_animation: bool,
	/// Single-player or connected: write a log of the player's positions to this file as the run goes (one JSON line for each update: the keys, the
	/// simulated and the drawn place, the collision facts and the camera; see docs/dev/running-the-client.md). Summarise it with
	/// tools/position_log_summary.py
	#[arg(long, value_name = "FILE.jsonl")]
	position_log: Option<PathBuf>,
	/// With --position-log: note only every Nth update (the first, then each Nth after it; 60 updates make a second)
	#[arg(long, value_name = "N", default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..), requires = "position_log")]
	position_log_every: u32,
	/// Single-player, without a window: play the key script (JSON lines, `tools/parity/player_motion/scripts.py`) from the start place it
	/// names, one update at a time, write the --position-log, and exit. The same file drives the stock replay of the player-motion harness
	#[arg(long, value_name = "FILE.jsonl", requires = "single_player")]
	input_script: Option<PathBuf>,
	/// With --input-script: leave when the script ends (the only way a script runs for now; the flag makes a command line say so)
	#[arg(long, requires = "input_script")]
	exit_after_script: bool,
	/// With --input-script and a window (--capture or --frames): run one update a frame with the script's keys and hold the world after script
	/// update N (the first update after the settle is 0), so --capture writes the picture of that update
	#[arg(long, value_name = "N", requires = "input_script")]
	step_to: Option<u64>,
}

/// The position log a run was asked for: where it goes and how many updates it skips between two notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionLogRequest {
	pub path: PathBuf,
	pub every: u32,
}

/// What a run is: the window's options and the game beside it.
#[derive(Debug, Clone)]
pub struct ClientRun {
	pub window: Options,
	/// The stock game's options this run starts with (the client options file, the server ini, the sandbox variables, and the
	/// `option.` overrides of the command line).
	pub options: LoadedOptions,
	/// The stock's cache folder of this run (`--cache-dir`, else the machine's): the Lua's files (the key bindings) live in it.
	pub cache_dir: Option<PathBuf>,
	pub mode: Mode,
	pub save: Option<PathBuf>,
	pub lua: bool,
	/// Single-player: the player is animated (the action state machine and the animator run for it).
	pub animation: bool,
	/// Single-player: the look of the player: the outfit (none draws the unclothed body) and the test switches.
	pub look: LookChoice,
	pub user: String,
	pub password: String,
	/// Single-player: the log of the player's positions.
	pub position_log: Option<PositionLogRequest>,
	/// Single-player: the key script to play (without a window, or in the window when a capture or a frame count is asked for).
	pub input_script: Option<PathBuf>,
	/// With a script in the window: the script update to hold at.
	pub step_to: Option<u64>,
}

impl Args {
	/// The stock options this command line asks for (`--cache-dir`, `--options`, the `option.` pairs of `--set`): what `--list-settings`
	/// shows, and what a run starts with.
	pub fn stock_options(&self) -> Result<LoadedOptions, String> {
		load_stock_options(
			self.cache_folder().as_deref(),
			self.options.clone(),
			&self.settings_pairs,
		)
	}

	/// The cache folder of this run: `--cache-dir`, else the machine's (`PZR_CACHE_DIR`, `[paths] cache_dir`), else none.
	fn cache_folder(&self) -> Option<PathBuf> {
		self.cache_dir.clone().or_else(cache_dir)
	}

	/// The plain options the plugins take. Fails when no install can be found.
	pub fn into_run(self) -> Result<ClientRun, String> {
		let cache_folder = self.cache_folder();
		let mode = match (self.menu, self.single_player, self.connect) {
			(_, _, Some(address)) => Mode::Connect(address),
			(true, _, None) => Mode::Menu,
			(false, true, None) => Mode::SinglePlayer,
			(false, false, None) => Mode::Viewer,
		};
		if self.position_log.is_some() && mode == Mode::Viewer {
			return Err("--position-log needs a game: --single-player or --connect".to_owned());
		}
		let adapter = match (self.software, self.adapter_name) {
			(true, _) => AdapterChoice::SoftwareOnly,
			(false, Some(name)) => AdapterChoice::Named(name),
			(false, None) => AdapterChoice::Automatic,
		};
		let mut settings = self.settings_pairs;
		settings.extend(self.profile.map(|name| format!("profile={name}")));
		if self.no_sound {
			settings.push("audio.mode=nosound".to_owned());
		}
		let options = load_stock_options(cache_folder.as_deref(), self.options, &settings)?;
		let camera = camera_options_of(
			&options,
			self.zoom_levels,
			self.no_zoom,
			self.auto_zoom,
			self.no_aim_pan,
		);
		let install = match self.install {
			Some(path) => path,
			None => oracle_install().map_err(|why| format!("{why}; give --install DIR"))?,
		};
		let run = ClientRun {
			window: Options {
				scene: scene_path(&self.scene),
				shot: self.shot,
				install,
				size: self.size,
				adapter,
				renderer: self.renderer,
				resizable: !self.fixed_size,
				no_vsync: self.no_vsync,
				fps_limit: self.fps_limit,
				frames: self.frames,
				capture: self.capture,
				report: self.report,
				pan_speed: self.pan_speed,
				camera,
				check_exact: self.check_exact,
				whole_canvases: self.whole_canvases,
				canvas_memory: self.canvas_memory,
				timing: self.timing,
				idle_rest: self.idle_rest,
				frame_trace: self.frame_trace,
				settings_file: self.settings,
				settings,
				stock_keys: options.keys.clone(),
				user_volumes: UserVolumes::from_sound_options(&SoundOptions::from_options(
					options.client.options(),
				)),
				aim_marker: AimMarkerOptions::from_options(options.client.options()),
				lighting: LightingOptions::from_options(options.client.options()),
			},
			options,
			cache_dir: cache_folder,
			mode,
			save: self.save,
			lua: self.lua,
			animation: !self.no_animation,
			look: LookChoice {
				outfit: (!self.no_outfit).then(|| self.outfit.clone()),
				make_up: self.makeup,
				hair_style: self.hair,
				female: self.female,
			},
			user: self.user,
			password: self.password,
			position_log: self.position_log.map(|path| PositionLogRequest {
				path,
				every: self.position_log_every,
			}),
			input_script: self.input_script,
			step_to: self.step_to,
		};
		check_settings(&run.window)?;
		Ok(run)
	}
}

/// Reads the stock's options: the files of the cache folder (or the one client file named), then the `option.` pairs of the command line.
/// With neither a folder nor a file every option is the stock's default.
fn load_stock_options(
	cache_dir: Option<&Path>,
	options_file: Option<PathBuf>,
	pairs: &[String],
) -> Result<LoadedOptions, String> {
	let mut files = cache_dir.map_or(OptionFiles::NONE, OptionFiles::in_cache_folder);
	if let Some(file) = options_file {
		files = files.with_client_file(file);
	}
	let mut pairs = pairs.to_vec();
	if !has_client_file(&files) && !names_zoom_levels(&pairs) {
		pairs.insert(0, format!("option.{FRESH_INSTALL_ZOOM_LEVELS}"));
	}
	let overrides = parse_option_overrides(&pairs).map_err(|why| why.to_string())?;
	load_options(&files, &overrides).map_err(|why| why.to_string())
}

/// The zoom levels a game that finds no `options.ini` writes into a fresh one (spec C6): 0.5 up to 2.0 in steps, as an `option.` pair.
const FRESH_INSTALL_ZOOM_LEVELS: &str = "zoomLevels2x=50;75;125;150;175;200";

/// Whether the client options come from a file that exists. A game without one starts as a fresh install, with the fresh file's zoom levels.
fn has_client_file(files: &OptionFiles) -> bool {
	files.client.as_ref().is_some_and(|path| path.exists())
}

fn names_zoom_levels(pairs: &[String]) -> bool {
	pairs.iter().any(|pair| pair.trim().starts_with("option.zoomLevels2x="))
}

/// The camera's options: the stock's (`zoom`, `zoomLevels2x`, `autozoom`, `panCameraWhileAiming`, `panCameraWhileDriving`), then the
/// flags of this run on top (`--zoom-levels`, `--no-zoom`, `--auto-zoom`, `--no-aim-pan`).
fn camera_options_of(
	options: &LoadedOptions,
	zoom_levels: Option<String>,
	no_zoom: bool,
	auto_zoom: bool,
	no_aim_pan: bool,
) -> CameraOptions {
	let stock = options.client.options();
	let mut camera = CameraOptions::from_stock_options(
		&ZoomOptions::from_options(stock),
		&ControlOptions::from_options(stock),
	);
	camera.zoom_levels_text = zoom_levels.unwrap_or(camera.zoom_levels_text);
	camera.zoom_enabled &= !no_zoom;
	camera.auto_zoom |= auto_zoom;
	camera.pan_while_aiming &= !no_aim_pan;
	camera
}

/// Reads every setting once, so a name no plugin declares, a value that is not one, or a key that is no key stops the program before a
/// window opens, with an error that lists the names that exist.
fn check_settings(options: &Options) -> Result<(), String> {
	client_settings(options)?;
	for note in key_bindings(options)?.notes {
		eprintln!("keys: {note}");
	}
	Ok(())
}

fn parse_size(text: &str) -> Result<(u32, u32), String> {
	let bad = || format!("WIDTHxHEIGHT, not {text:?}");
	let (width, height) = text.split_once('x').ok_or_else(bad)?;
	let number = |t: &str| t.parse::<u32>().ok().filter(|n| *n > 0).ok_or_else(bad);
	Ok((number(width)?, number(height)?))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn run(words: &[&str]) -> Result<ClientRun, String> {
		let mut args = vec!["pz-client", "--install", "/game"];
		args.extend(words);
		Args::try_parse_from(args).map_err(|why| why.to_string())?.into_run()
	}

	#[test]
	fn the_window_presents_on_every_pass_unless_it_is_told_to_rest() {
		let default = run(&[]).expect("no options").window;
		assert!(!default.idle_rest);
		assert!(default.shows_every_pass());
		assert!(!default.counts_frames());
		let resting = run(&["--idle-rest"]).expect("--idle-rest").window;
		assert!(resting.idle_rest);
		assert!(!resting.shows_every_pass());
		assert!(run(&["--idle-rest", "--frames", "3"]).expect("both").window.shows_every_pass());
	}

	#[test]
	fn the_old_flags_are_read_with_their_values() {
		let run = run(&[
			"--scene",
			"x.json",
			"--shot",
			"s",
			"--size",
			"800x600",
			"--frames",
			"3",
			"--capture",
			"a.png",
			"--software",
			"--no-vsync",
			"--fixed-size",
		])
		.unwrap();
		let options = run.window;
		assert_eq!(options.scene, PathBuf::from("x.json"));
		assert_eq!(options.shot.as_deref(), Some("s"));
		assert_eq!(options.size, (800, 600));
		assert_eq!(options.frames, 3);
		assert_eq!(options.adapter, AdapterChoice::SoftwareOnly);
		assert!(options.no_vsync && !options.resizable);
		assert_eq!(run.mode, Mode::Viewer);
	}

	#[test]
	fn the_defaults_are_the_old_clients() {
		let options = run(&[]).unwrap().window;
		assert_eq!(options.size, (1280, 720));
		assert_eq!(options.frames, 0);
		assert!(options.resizable && !options.no_vsync && !options.check_exact);
		assert_eq!(options.fps_limit, 0, "no frame-rate limit unless asked for");
		assert_eq!(options.adapter, AdapterChoice::Automatic);
		assert_eq!(options.pan_speed, PAN_PIXELS_PER_SECOND);
		assert_eq!(options.canvas_memory, CanvasMemory::Auto);
	}

	#[test]
	fn the_frame_rate_limit_is_read_and_zero_means_none() {
		assert_eq!(run(&["--fps-limit", "144"]).unwrap().window.fps_limit, 144);
		assert_eq!(run(&["--fps-limit", "0"]).unwrap().window.fps_limit, 0);
		assert!(run(&["--fps-limit", "-5"]).is_err());
		assert!(run(&["--fps-limit", "fast"]).is_err());
	}

	#[test]
	fn settings_and_the_profile_become_pairs_in_order() {
		let options = run(&[
			"--set",
			"audio.mode=nosound",
			"--set",
			"audio.master_volume=0.5",
			"--profile",
			"faithful",
		])
		.unwrap()
		.window;
		assert_eq!(
			options.settings,
			["audio.mode=nosound", "audio.master_volume=0.5", "profile=faithful"]
		);
	}

	#[test]
	fn the_renderer_defaults_to_vanilla_and_can_be_named() {
		assert_eq!(run(&[]).unwrap().window.renderer, RendererKind::Vanilla);
		assert_eq!(
			run(&["--renderer", "enhanced"]).unwrap().window.renderer,
			RendererKind::Enhanced
		);
	}

	#[test]
	fn a_bare_scene_name_is_a_file_of_the_scene_folder() {
		let scene = run(&["--scene", "r_zoom"]).unwrap().window.scene;
		assert!(scene.ends_with("tools/oracle/screen_scenes/r_zoom.json"), "{scene:?}");
	}

	#[test]
	fn the_adapter_can_be_named() {
		let options = run(&["--adapter-name", "RTX"]).unwrap().window;
		assert_eq!(options.adapter, AdapterChoice::Named("RTX".to_owned()));
	}

	#[test]
	fn a_game_is_chosen_by_one_flag() {
		assert_eq!(run(&["--single-player"]).unwrap().mode, Mode::SinglePlayer);
		let connected = run(&["--connect", "127.0.0.1:16261"]).unwrap();
		assert_eq!(connected.mode, Mode::Connect("127.0.0.1:16261".parse().unwrap()));
		assert!(run(&["--single-player", "--connect", "127.0.0.1:16261"]).is_err());
	}

	#[test]
	fn the_position_log_is_a_flag_of_a_game_with_a_thinning_step() {
		assert_eq!(run(&["--single-player"]).unwrap().position_log, None);
		let logged = run(&["--single-player", "--position-log", "p.jsonl"]).unwrap();
		assert_eq!(
			logged.position_log,
			Some(PositionLogRequest {
				path: PathBuf::from("p.jsonl"),
				every: 1
			})
		);
		let thinned =
			run(&["--single-player", "--position-log", "p.jsonl", "--position-log-every", "6"]);
		assert_eq!(thinned.unwrap().position_log.unwrap().every, 6);
		assert!(run(&["--position-log", "p.jsonl"]).is_err(), "no game, nothing to log");
		let connected = run(&["--connect", "127.0.0.1:16261", "--position-log", "p.jsonl"]);
		assert!(connected.unwrap().position_log.is_some(), "a connected game logs too");
		assert!(run(&["--single-player", "--position-log-every", "6"]).is_err());
		assert!(
			run(&["--single-player", "--position-log", "p", "--position-log-every", "0"]).is_err()
		);
	}

	#[test]
	fn a_key_script_is_a_single_player_flag() {
		assert_eq!(run(&["--single-player"]).unwrap().input_script, None);
		let scripted =
			run(&["--single-player", "--input-script", "k.jsonl", "--exit-after-script"]);
		assert_eq!(scripted.unwrap().input_script, Some(PathBuf::from("k.jsonl")));
		assert!(run(&["--input-script", "k.jsonl"]).is_err(), "no game, nothing to play");
		assert!(run(&["--single-player", "--exit-after-script"]).is_err(), "no script to leave");
	}

	#[test]
	fn the_look_switches_are_single_player_flags_and_make_up_is_a_list() {
		let plain = run(&["--single-player"]).unwrap().look;
		assert_eq!(plain, LookChoice::in_outfit(DEFAULT_OUTFIT));
		let asked = run(&[
			"--single-player",
			"--no-outfit",
			"--makeup",
			"LipsRed,FullFaceClown1",
			"--hair",
			"Bald",
			"--female",
		])
		.unwrap()
		.look;
		assert_eq!(asked.outfit, None);
		assert_eq!(asked.make_up, ["LipsRed", "FullFaceClown1"]);
		assert_eq!(asked.hair_style.as_deref(), Some("Bald"));
		assert!(asked.female);
		for flag in [["--makeup", "LipsRed"], ["--hair", "Bald"], ["--female", ""]] {
			let words: Vec<&str> = flag.iter().copied().filter(|word| !word.is_empty()).collect();
			assert!(run(&words).is_err(), "{flag:?} needs a game");
		}
	}

	#[test]
	fn bad_values_and_unknown_flags_are_errors() {
		assert!(run(&["--size", "800"]).is_err());
		assert!(run(&["--frames", "many"]).is_err());
		assert!(run(&["--nonsense", "1"]).is_err());
		assert!(run(&["--connect", "not-an-address"]).is_err());
		assert!(run(&["--renderer", "painted"]).is_err());
	}
}
