//! The command line of the client and what it is turned into: the plain options the window runner takes, and the client's own choices
//! (which game to play beside the window).
//!
//! Two layers (spec `spec/ui/command-line.md` CL51, task CL1, plan `docs/plans/cli.md`). The words in front of the first bare word `pzr` are the
//! stock's arguments, read by `pz-cli` from its table (`-cachedir=`, `-nosound`, `+connect`, `+password`, and the stock words the client does
//! not build yet). The word `pzr` and everything after it is the holder, our own commands and options ([`crate::holder`]), read with `clap`
//! into [`Args`]. With no `pzr` the client starts as the stock does: logo, terms, main menu.

use std::path::{Path, PathBuf};

use crate::holder::{Command, DEFAULT_USER, Holder, PROGRAM_NAME, PlayArgs, RecordArgs, ReplayArgs, SettingsAction};
use crate::play::look_choice::LookChoice;
use crate::play::player_look::DEFAULT_OUTFIT;
use clap::{CommandFactory, FromArgMatches};
use pz_audio::UserVolumes;
use pz_camera::ecs::resources::options::CameraOptions;
use pz_cli::{Program, Request, StockArgs};
use pz_install_finder::working_folder_install;
use pz_core::local_config::{cache_dir, oracle_install};
use pz_options::{
	AimMarkerOptions, ControlOptions, LightingOptions, LoadedOptions, OptionFiles, SoundOptions,
	ZoomOptions, load_options, parse_option_overrides,
};
use pz_render_window::logic::engine_settings::{client_settings, key_bindings};
use pz_render_window::logic::options::{AdapterChoice, DEFAULT_SCENE, Options, scene_path};

use crate::logic::mode::{Mode, parse_address};
use crate::play::script_run::read_script;
use crate::types::flag_sample::FlagBox;

/// The password of `connect` when neither `--password` nor `+password` names one.
pub const DEFAULT_PASSWORD: &str = "pzr";

/// What the command line asks the program to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
	/// Print the credit lines and exit.
	Credits,
	/// Print the settings and exit.
	ListSettings,
	/// Run a module command (`pzr modules`, `pzr repair`) and exit.
	ModuleCommand,
	/// Play a recording again (`pzr replay`) and exit.
	Replay,
	/// Open the window with a start: the menu, the viewer, a game.
	Window,
}

/// A command line read: the holder's commands and options, and what the stock layer found in front of the word `pzr`.
#[derive(Debug)]
pub struct Args {
	holder: Holder,
	stock: StockArgs,
	/// The lines the stock layer wants written: unknown words and words not built yet.
	notices: Vec<String>,
	/// `--help` or `--version` in front of `pzr`.
	request: Option<Request>,
}

/// The position log a run was asked for: where it goes and how many updates it skips between two notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PositionLogRequest {
	pub path: PathBuf,
	pub every: u32,
}

/// Which updates the bone log notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoneKind {
	/// The live log: the first update, then every Nth.
	Every(u32),
	/// A script's dump: the updates its head names in `shots` (counted from the first update after its `settle`), in files named after the
	/// script.
	Shots {
		name: String,
		settle: u64,
		shots: Vec<u64>,
	},
}

/// The bone log or dump a run was asked for: the folder it goes into and which updates it notes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoneRequest {
	pub dir: PathBuf,
	pub kind: BoneKind,
}

/// The flag log a run was asked for: the folder, and what the script's head says of the run.
#[derive(Debug, Clone, PartialEq)]
pub struct FlagRequest {
	pub dir: PathBuf,
	/// The scenario's name: the file is `<name>.jsonl`.
	pub name: String,
	pub settle: u64,
	pub updates: u64,
	pub start: (f64, f64, i32),
	/// The squares written at every update.
	pub area: FlagBox,
}

/// Squares each way from the start place that the flag log covers when the script's head names no box: 27 by 21.
const FLAG_BOX_HALF_WIDTH: i32 = 13;
const FLAG_BOX_HALF_HEIGHT: i32 = 10;

/// What a run is: the window's options and the game beside it.
#[derive(Debug, Clone)]
pub struct ClientRun {
	pub window: Options,
	/// The stock game's options this run starts with (the client options file, the server ini, the sandbox variables, and the
	/// `option.` overrides of the command line).
	pub options: LoadedOptions,
	/// The stock's cache folder of this run (`-cachedir=`, else the machine's): the Lua's files (the key bindings) live in it.
	pub cache_dir: Option<PathBuf>,
	/// `-debug`, `-imgui` or `-imguidebugviewports` was given: the Lua host starts in debug mode (spec/ui/debug-mode.md DB1).
	pub debug_mode: bool,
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
	/// Single-player: the log or dump of the player's bones.
	pub bones: Option<BoneRequest>,
	/// A script run: the log of the flags of the played character's view.
	pub flags: Option<FlagRequest>,
	/// Single-player: the key script to play (without a window, or in the window when a capture or a frame count is asked for).
	pub input_script: Option<PathBuf>,
	/// With a script in the window: the script update to hold at.
	pub step_to: Option<u64>,
}

impl Args {
	/// Reads the process's command line: the stock layer first, then the holder. A bad holder word, `--help` and `--version` end the process
	/// here; the lines of the stock layer are written to the error output.
	pub fn parse() -> Args {
		let args = match Args::try_parse_from(std::env::args()) {
			Ok(args) => args,
			Err(why) => why.exit(),
		};
		pz_cli::write_notices(&args.notices);
		args.answer_request();
		args
	}

	/// Reads a command line whose first word is the program's name; the lines of the stock layer stay in the result.
	pub fn try_parse_from<I, T>(words: I) -> Result<Args, clap::Error>
	where
		I: IntoIterator<Item = T>,
		T: Into<String>,
	{
		let mut words = words.into_iter().map(Into::into);
		let _program = words.next();
		let words: Vec<String> = words.collect();
		let line = pz_cli::parse(Program::Client, &words);
		let holder_words = std::iter::once(PROGRAM_NAME.to_owned()).chain(line.holder_words);
		// the bare word `pzr` with nothing after it lists the commands; no word at all is the normal start
		let command = Holder::command().arg_required_else_help(line.has_holder);
		let mut matches = command.try_get_matches_from(holder_words)?;
		Ok(Args {
			holder: Holder::from_arg_matches_mut(&mut matches)?,
			stock: line.stock,
			notices: line.notices,
			request: line.request,
		})
	}

	/// `--help` prints the stock's table and then the holder's help; `--version` the version line. Both end the process.
	fn answer_request(&self) {
		match self.request {
			Some(Request::Help) => {
				println!("{}", pz_cli::help_text(Program::Client));
				println!("{}", Holder::command().render_long_help());
				std::process::exit(0);
			}
			Some(Request::Version) => {
				print!("{}", Holder::command().render_version());
				std::process::exit(0);
			}
			None => {}
		}
	}

	/// What the program does: print and exit, or open the window.
	pub fn job(&self) -> Job {
		match &self.holder.command {
			Some(Command::Credits) => Job::Credits,
			Some(Command::Settings(settings)) => match settings.action {
				SettingsAction::List => Job::ListSettings,
			},
			Some(Command::Modules(_) | Command::Repair(_)) => Job::ModuleCommand,
			Some(Command::Replay(_)) => Job::Replay,
			_ => Job::Window,
		}
	}

	/// The options of `pzr record`, when the command line is one.
	pub fn record_request(&self) -> Option<&RecordArgs> {
		match &self.holder.command {
			Some(Command::Record(record)) => Some(record),
			_ => None,
		}
	}

	/// The options of `pzr replay`, for `Job::Replay`.
	pub fn replay_request(&self) -> Option<&ReplayArgs> {
		match &self.holder.command {
			Some(Command::Replay(replay)) => Some(replay),
			_ => None,
		}
	}

	/// The module command this command line holds, for `Job::ModuleCommand`.
	pub fn module_command(&self) -> Option<pz_modules::cli::ModuleCommand<'_>> {
		match &self.holder.command {
			Some(Command::Modules(modules)) => Some(pz_modules::cli::ModuleCommand::Modules(modules)),
			Some(Command::Repair(repair)) => Some(pz_modules::cli::ModuleCommand::Repair(repair)),
			_ => None,
		}
	}

	/// The stock options this command line asks for (`-cachedir=`, `--options`, the `option.` pairs of `--set`): what `settings list`
	/// shows, and what a run starts with.
	pub fn stock_options(&self) -> Result<LoadedOptions, String> {
		load_stock_options(
			self.cache_folder()?.as_deref(),
			self.holder.shared.options.clone(),
			&self.holder.shared.settings_pairs,
		)
	}

	/// The cache folder of this run: `-cachedir=` (made if it is not there), else the machine's (`PZR_CACHE_DIR`, `[paths] cache_dir`),
	/// else none.
	fn cache_folder(&self) -> Result<Option<PathBuf>, String> {
		let Some(folder) = &self.stock.cache_folder else {
			return Ok(cache_dir());
		};
		std::fs::create_dir_all(folder)
			.map_err(|why| format!("cannot make the cache folder {}: {why}", folder.display()))?;
		Ok(Some(folder.clone()))
	}

	/// The start this command line asks for: `connect`, the commands of a game, the viewer, or, with no command, the stock's own start
	/// (the stock word `+connect` with an address makes it a session).
	fn mode(&self) -> Result<Mode, String> {
		let stock_address =
			self.stock.connect_address.as_deref().and_then(|text| parse_address(text).ok());
		match &self.holder.command {
			None | Some(Command::Record(_)) => Ok(stock_address.map_or(Mode::Menu, Mode::Connect)),
			Some(Command::Play(_) | Command::Script(_)) => Ok(Mode::SinglePlayer),
			Some(Command::View(_)) => Ok(Mode::Viewer),
			Some(Command::Connect(connect)) => Ok(Mode::Connect(connect.address)),
			Some(
				Command::Credits | Command::Settings(_) | Command::Modules(_) | Command::Repair(_) | Command::Replay(_),
			) => {
				Err("this command opens no window".to_owned())
			}
		}
	}

	/// The options of the game the command starts, or the plain defaults.
	fn game(&self) -> GameChoice {
		match &self.holder.command {
			Some(Command::Connect(connect)) => GameChoice {
				animation: !connect.animation.no_animation,
				..GameChoice::default()
			},
			Some(command) => command.own_game().map_or_else(GameChoice::default, GameChoice::of),
			None => GameChoice::default(),
		}
	}

	/// The scene and shot the window starts from: the viewer's or the game's, else the default scene.
	fn scene_and_shot(&self) -> (String, Option<String>) {
		match &self.holder.command {
			Some(Command::View(view)) => (view.scene.clone(), view.shot.clone()),
			Some(command) => command.own_game().map_or_else(
				|| (DEFAULT_SCENE.to_owned(), None),
				|play| (play.scene.clone(), play.shot.clone()),
			),
			None => (DEFAULT_SCENE.to_owned(), None),
		}
	}

	/// The account of a session: `--user` and `--password`, else the stock word `+password`, else fixed ones.
	fn account(&self) -> (String, String) {
		let (user, password) = match &self.holder.command {
			Some(Command::Connect(connect)) => (connect.user.clone(), connect.password.clone()),
			_ => (DEFAULT_USER.to_owned(), None),
		};
		let password = password.or_else(|| self.stock.password.clone());
		(user, password.unwrap_or_else(|| DEFAULT_PASSWORD.to_owned()))
	}

	/// The bone log or dump the command line asks for: `--bone-log DIR`, or `--bone-dump DIR` of a script (its head's `shots`).
	fn bone_request(&self) -> Result<Option<BoneRequest>, String> {
		if let Some(dir) = &self.holder.shared.bone_log {
			return Ok(Some(BoneRequest {
				dir: dir.clone(),
				kind: BoneKind::Every(self.holder.shared.bone_every),
			}));
		}
		let Some(Command::Script(script)) = &self.holder.command else {
			return Ok(None);
		};
		let Some(dir) = &script.bone_dump else {
			return Ok(None);
		};
		let parsed = read_script(&script.file)?;
		if parsed.shots.is_empty() {
			return Err(format!(
				"--bone-dump needs a script whose first line has \"shots\":[...]; {} has none",
				script.file.display()
			));
		}
		Ok(Some(BoneRequest {
			dir: dir.clone(),
			kind: BoneKind::Shots {
				name: parsed.name,
				settle: parsed.settle,
				shots: parsed.shots,
			},
		}))
	}

	/// The flag log the command line asks for: `--flag-log DIR` of a script.
	fn flag_request(&self) -> Result<Option<FlagRequest>, String> {
		let Some(dir) = &self.holder.shared.flag_log else {
			return Ok(None);
		};
		let Some(Command::Script(script)) = &self.holder.command else {
			return Err("--flag-log needs the command script".to_owned());
		};
		let parsed = read_script(&script.file)?;
		let (x, y, level) = parsed.start;
		let [x0, y0, x1, y1] = parsed.flag_box.unwrap_or([
			x.floor() as i32 - FLAG_BOX_HALF_WIDTH,
			y.floor() as i32 - FLAG_BOX_HALF_HEIGHT,
			x.floor() as i32 + FLAG_BOX_HALF_WIDTH,
			y.floor() as i32 + FLAG_BOX_HALF_HEIGHT,
		]);
		Ok(Some(FlagRequest {
			dir: dir.clone(),
			name: parsed.name,
			settle: parsed.settle,
			updates: parsed.updates,
			start: parsed.start,
			area: FlagBox {
				x0,
				y0,
				x1,
				y1,
				level,
			},
		}))
	}

	/// The plain options the plugins take. Fails when no install can be found.
	pub fn into_run(self) -> Result<ClientRun, String> {
		let mode = self.mode()?;
		let cache_folder = self.cache_folder()?;
		let game = self.game();
		let (scene, shot) = self.scene_and_shot();
		let (user, password) = self.account();
		let (input_script, step_to) = match &self.holder.command {
			Some(Command::Script(script)) => (Some(script.file.clone()), script.step_to),
			_ => (None, None),
		};
		let bones = self.bone_request()?;
		let flags = self.flag_request()?;
		let Holder {
			shared,
			window,
			..
		} = self.holder;
		if shared.position_log.is_some()
			&& !matches!(mode, Mode::SinglePlayer | Mode::Connect(_) | Mode::Menu)
		{
			return Err(
				"--position-log needs a game: the commands play, script and connect, or a game started from the menu"
					.to_owned(),
			);
		}
		if bones.is_some() && !matches!(mode, Mode::SinglePlayer | Mode::Connect(_) | Mode::Menu) {
			return Err(
				"--bone-log and --bone-dump need a game: the commands play and script, or a game started from the menu"
					.to_owned(),
			);
		}
		if bones.is_some() && !game.animation {
			return Err(
				"--bone-log and --bone-dump need the animation (not --no-animation)".to_owned()
			);
		}
		let adapter = match (window.software, window.adapter_name) {
			(true, _) => AdapterChoice::SoftwareOnly,
			(false, Some(name)) => AdapterChoice::Named(name),
			(false, None) => AdapterChoice::Automatic,
		};
		let mut settings = shared.settings_pairs;
		settings.extend(shared.profile.map(|name| format!("profile={name}")));
		if self.stock.no_sound {
			settings.push("audio.mode=nosound".to_owned());
		}
		let options = load_stock_options(cache_folder.as_deref(), shared.options, &settings)?;
		let camera = camera_options_of(
			&options,
			window.zoom_levels,
			window.no_zoom,
			window.auto_zoom,
			window.no_aim_pan,
		);
		let install = match shared.install.or_else(working_folder_install) {
			Some(path) => path,
			None => oracle_install().map_err(|why| format!("{why}; give pzr --install DIR"))?,
		};
		let run = ClientRun {
			window: Options {
				scene: scene_path(&scene),
				shot,
				install,
				size: window.window,
				adapter,
				renderer: window.renderer,
				resizable: !window.fixed_size,
				no_vsync: window.no_vsync,
				fps_limit: window.fps_limit,
				frames: window.frames,
				capture: window.capture,
				report: shared.report,
				pan_speed: window.pan_speed,
				camera,
				check_exact: window.check_exact,
				whole_canvases: window.whole_canvases,
				canvas_memory: window.canvas_memory,
				timing: shared.timing,
				idle_rest: window.idle_rest,
				frame_trace: shared.frame_trace,
				settings_file: shared.settings,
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
			debug_mode: self.stock.debug,
			mode,
			save: game.save,
			lua: game.lua,
			animation: game.animation,
			look: game.look,
			user,
			password,
			position_log: shared.position_log.map(|path| PositionLogRequest {
				path,
				every: shared.position_log_every,
			}),
			bones,
			flags,
			input_script,
			step_to,
		};
		check_settings(&run.window)?;
		Ok(run)
	}
}

/// What the commands of a game choose beside the scene: the world's files, the animation and the character's look.
struct GameChoice {
	save: Option<PathBuf>,
	lua: bool,
	animation: bool,
	look: LookChoice,
}

impl GameChoice {
	fn of(play: &PlayArgs) -> GameChoice {
		GameChoice {
			save: play.save.clone(),
			lua: play.lua,
			animation: !play.animation.no_animation,
			look: LookChoice {
				outfit: (!play.no_outfit).then(|| play.outfit.clone()),
				make_up: play.makeup.clone(),
				hair_style: play.hair.clone(),
				female: play.female,
			},
		}
	}
}

impl Default for GameChoice {
	fn default() -> GameChoice {
		GameChoice {
			save: None,
			lua: false,
			animation: true,
			look: LookChoice::in_outfit(DEFAULT_OUTFIT),
		}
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

#[cfg(test)]
mod tests {
	use super::*;
	use pz_camera::logic::camera::PAN_PIXELS_PER_SECOND;
	use pz_render_shared::gpu::CanvasMemory;
	use pz_render_window::logic::renderer_kind::RendererKind;

	/// The run of a command line: the stock words, then `pzr`, our `--install` and the holder's words.
	fn run_with_stock(
		stock: &[&str],
		holder: &[&str],
	) -> Result<ClientRun, String> {
		let mut args = vec!["pz-client"];
		args.extend(stock);
		args.extend(["pzr", "--install", "/game"]);
		args.extend(holder);
		Args::try_parse_from(args).map_err(|why| why.to_string())?.into_run()
	}

	fn run(words: &[&str]) -> Result<ClientRun, String> {
		run_with_stock(&[], words)
	}

	#[test]
	fn no_command_is_the_stock_start_with_the_menu() {
		assert_eq!(run(&[]).unwrap().mode, Mode::Menu);
		let plain = Args::try_parse_from(["pz-client"]).unwrap();
		assert_eq!(plain.job(), Job::Window);
		assert!(plain.holder.command.is_none());
	}

	#[test]
	fn the_word_pzr_alone_asks_for_the_list_of_commands() {
		let why = Args::try_parse_from(["pz-client", "pzr"]).unwrap_err();
		assert_eq!(why.kind(), clap::error::ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand);
		let help = why.to_string();
		for command in ["play", "view", "connect", "credits", "script", "settings", "modules", "repair"] {
			assert!(help.contains(command), "{command} is not in the list: {help}");
		}
	}

	#[test]
	fn a_mistyped_command_names_the_nearest() {
		let why = Args::try_parse_from(["pz-client", "pzr", "plya"]).unwrap_err().to_string();
		assert!(why.contains("play"), "{why}");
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
	fn the_window_options_stand_before_or_after_the_command() {
		let before = run(&["--window", "800x600", "--frames", "3", "view", "x.json"]).unwrap();
		let after = run(&["view", "x.json", "--window", "800x600", "--frames", "3"]).unwrap();
		for run in [before, after] {
			assert_eq!(run.window.size, (800, 600));
			assert_eq!(run.window.frames, 3);
			assert_eq!(run.window.scene, PathBuf::from("x.json"));
		}
	}

	#[test]
	fn the_viewer_reads_its_scene_and_shot() {
		let run = run(&[
			"view",
			"x.json",
			"--shot",
			"s",
			"--software",
			"--no-vsync",
			"--fixed-size",
			"--capture",
			"a.png",
		])
		.unwrap();
		let options = run.window;
		assert_eq!(options.scene, PathBuf::from("x.json"));
		assert_eq!(options.shot.as_deref(), Some("s"));
		assert_eq!(options.capture, Some(PathBuf::from("a.png")));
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
		let scene = run(&["view", "r_zoom"]).unwrap().window.scene;
		assert!(scene.ends_with("tools/oracle/screen_scenes/r_zoom.json"), "{scene:?}");
	}

	#[test]
	fn the_adapter_can_be_named() {
		let options = run(&["--adapter-name", "RTX"]).unwrap().window;
		assert_eq!(options.adapter, AdapterChoice::Named("RTX".to_owned()));
	}

	#[test]
	fn a_game_is_chosen_by_one_command() {
		assert_eq!(run(&["play"]).unwrap().mode, Mode::SinglePlayer);
		let connected = run(&["connect", "127.0.0.1:16261"]).unwrap();
		assert_eq!(connected.mode, Mode::Connect("127.0.0.1:16261".parse().unwrap()));
		assert!(run(&["connect", "not-an-address"]).is_err());
		assert!(run(&["connect"]).is_err(), "a session needs the server's address");
		assert!(run(&["play", "connect", "127.0.0.1:16261"]).is_err());
	}

	#[test]
	fn the_animation_switch_is_an_option_of_a_game_and_of_a_session() {
		assert!(run(&["play"]).unwrap().animation);
		assert!(!run(&["play", "--no-animation"]).unwrap().animation);
		assert!(!run(&["connect", "127.0.0.1:1", "--no-animation"]).unwrap().animation);
		assert!(run(&["view", "--no-animation"]).is_err());
	}

	#[test]
	fn the_stock_word_connect_starts_a_session_when_there_is_no_command() {
		let run = run_with_stock(&["+connect", "127.0.0.1:16261", "+password", "x"], &[]).unwrap();
		assert_eq!(run.mode, Mode::Connect("127.0.0.1:16261".parse().unwrap()));
		assert_eq!(run.password, "x");
		let explicit = run_with_stock(&["+connect", "127.0.0.1:1"], &["play"]).unwrap();
		assert_eq!(explicit.mode, Mode::SinglePlayer, "a command is what was asked for");
	}

	#[test]
	fn the_account_of_a_session_is_the_commands_or_the_stock_words_or_fixed() {
		let fixed = run(&["connect", "127.0.0.1:1"]).unwrap();
		assert_eq!(
			(fixed.user.as_str(), fixed.password.as_str()),
			(DEFAULT_USER, DEFAULT_PASSWORD)
		);
		let named = run(&["connect", "127.0.0.1:1", "--user", "u", "--password", "p"]).unwrap();
		assert_eq!((named.user.as_str(), named.password.as_str()), ("u", "p"));
	}

	#[test]
	fn the_bone_log_is_an_option_of_a_game_with_a_thinning_step() {
		assert_eq!(run(&["play"]).unwrap().bones, None);
		let logged = run(&["play", "--bone-log", "bones"]).unwrap().bones.unwrap();
		assert_eq!(logged.dir, PathBuf::from("bones"));
		assert_eq!(logged.kind, BoneKind::Every(1));
		let thinned = run(&["--bone-log", "bones", "--bone-every", "6", "play"]).unwrap();
		assert_eq!(thinned.bones.unwrap().kind, BoneKind::Every(6));
		assert!(run(&["view", "--bone-log", "bones"]).is_err(), "no game, no bones");
		assert!(run(&["--bone-log", "bones"]).is_ok(), "a game started from the menu logs too");
		assert!(run(&["play", "--bone-every", "6"]).is_err());
		assert!(run(&["play", "--bone-log", "b", "--bone-every", "0"]).is_err());
		assert!(
			run(&["play", "--bone-log", "b", "--no-animation"]).is_err(),
			"no pose without the animation"
		);
	}

	#[test]
	fn the_flag_log_is_an_option_of_a_script_and_reads_its_box_from_the_head() {
		let folder = std::env::temp_dir().join(format!("pzr-args-flags-{}", std::process::id()));
		std::fs::create_dir_all(&folder).unwrap();
		let boxed = folder.join("boxed.jsonl");
		std::fs::write(
			&boxed,
			r#"{"kind":"scenario","name":"b","start":[10.5,20.5,1],"settle":30,"updates":10,"box":[1,2,3,4]}"#,
		)
		.unwrap();
		let plain = folder.join("plain.jsonl");
		std::fs::write(
			&plain,
			r#"{"kind":"scenario","name":"p","start":[10.5,20.5,0],"updates":10}"#,
		)
		.unwrap();
		let flags = |file: &Path| {
			run(&["script", &file.display().to_string(), "--flag-log", "flags"]).unwrap().flags
		};
		let boxed = flags(&boxed).unwrap();
		assert_eq!((boxed.name.as_str(), boxed.settle, boxed.updates), ("b", 30, 10));
		assert_eq!(
			boxed.area,
			FlagBox {
				x0: 1,
				y0: 2,
				x1: 3,
				y1: 4,
				level: 1
			}
		);
		let plain = flags(&plain).unwrap();
		assert_eq!(
			plain.area,
			FlagBox {
				x0: -3,
				y0: 10,
				x1: 23,
				y1: 30,
				level: 0
			}
		);
		assert_eq!(run(&["play"]).unwrap().flags, None);
		assert!(run(&["play", "--flag-log", "flags"]).is_err(), "a flag log needs a script");
		let _ = std::fs::remove_dir_all(&folder);
	}

	#[test]
	fn the_bone_dump_is_an_option_of_a_script_with_shots() {
		let folder = std::env::temp_dir().join(format!("pzr-args-dump-{}", std::process::id()));
		std::fs::create_dir_all(&folder).unwrap();
		let with_shots = folder.join("with.jsonl");
		std::fs::write(
			&with_shots,
			r#"{"kind":"scenario","name":"s","start":[1,2,0],"settle":30,"updates":10,"shots":[3,9]}"#,
		)
		.unwrap();
		let without = folder.join("without.jsonl");
		std::fs::write(&without, r#"{"kind":"scenario","name":"s","start":[1,2,0],"updates":10}"#)
			.unwrap();
		let words = |file: &Path| {
			vec![
				"script".to_owned(),
				file.display().to_string(),
				"--bone-dump".to_owned(),
				"dumps".to_owned(),
			]
		};
		let words_with = words(&with_shots);
		let dump =
			run(&words_with.iter().map(String::as_str).collect::<Vec<_>>()).unwrap().bones.unwrap();
		assert_eq!(
			dump.kind,
			BoneKind::Shots {
				name: "s".to_owned(),
				settle: 30,
				shots: vec![3, 9]
			}
		);
		let words_without = words(&without);
		assert!(run(&words_without.iter().map(String::as_str).collect::<Vec<_>>()).is_err());
		assert!(
			run(&["play", "--bone-dump", "d"]).is_err(),
			"a dump is the script command's option"
		);
		let words_both =
			[words_with.as_slice(), &["--bone-log".to_owned(), "b".to_owned()]].concat();
		assert!(run(&words_both.iter().map(String::as_str).collect::<Vec<_>>()).is_err());
		let _ = std::fs::remove_dir_all(&folder);
	}

	#[test]
	fn the_position_log_is_an_option_of_a_game_with_a_thinning_step() {
		assert_eq!(run(&["play"]).unwrap().position_log, None);
		let logged = run(&["play", "--position-log", "p.jsonl"]).unwrap();
		assert_eq!(
			logged.position_log,
			Some(PositionLogRequest {
				path: PathBuf::from("p.jsonl"),
				every: 1
			})
		);
		let thinned = run(&["--position-log", "p.jsonl", "--position-log-every", "6", "play"]);
		assert_eq!(thinned.unwrap().position_log.unwrap().every, 6);
		assert!(run(&["view", "--position-log", "p.jsonl"]).is_err(), "no game, nothing to log");
		assert!(
			run(&["--position-log", "p.jsonl"]).unwrap().position_log.is_some(),
			"a game started from the menu logs too"
		);
		let connected = run(&["connect", "127.0.0.1:16261", "--position-log", "p.jsonl"]);
		assert!(connected.unwrap().position_log.is_some(), "a connected game logs too");
		assert!(run(&["play", "--position-log-every", "6"]).is_err());
		assert!(run(&["play", "--position-log", "p", "--position-log-every", "0"]).is_err());
	}

	#[test]
	fn a_key_script_is_a_command_of_its_own_with_the_game_options() {
		assert_eq!(run(&["play"]).unwrap().input_script, None);
		let scripted = run(&["script", "k.jsonl", "--then-exit", "--hair", "Bald"]).unwrap();
		assert_eq!(scripted.input_script, Some(PathBuf::from("k.jsonl")));
		assert_eq!(scripted.mode, Mode::SinglePlayer);
		assert_eq!(scripted.look.hair_style.as_deref(), Some("Bald"));
		assert_eq!(run(&["script", "k.jsonl", "--step-to", "5"]).unwrap().step_to, Some(5));
		assert!(run(&["script"]).is_err(), "no script to play");
		assert!(run(&["play", "--step-to", "5"]).is_err(), "--step-to belongs to script");
	}

	#[test]
	fn the_look_switches_are_options_of_a_game_and_make_up_is_a_list() {
		let plain = run(&["play"]).unwrap().look;
		assert_eq!(plain, LookChoice::in_outfit(DEFAULT_OUTFIT));
		let asked = run(&[
			"play",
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
			assert!(run(&words).is_err(), "{flag:?} belongs to a game");
			assert!(
				run(&[&["view"][..], &words[..]].concat()).is_err(),
				"{flag:?} is not for the viewer"
			);
		}
	}

	#[test]
	fn the_print_commands_open_no_window() {
		let credits = Args::try_parse_from(["pz-client", "pzr", "credits"]).unwrap();
		assert_eq!(credits.job(), Job::Credits);
		assert!(credits.into_run().is_err());
		let settings = Args::try_parse_from(["pz-client", "pzr", "settings", "list"]).unwrap();
		assert_eq!(settings.job(), Job::ListSettings);
		assert!(Args::try_parse_from(["pz-client", "pzr", "settings"]).is_err());
	}

	#[test]
	fn bad_values_and_unknown_words_are_errors() {
		assert!(run(&["--window", "800"]).is_err());
		assert!(run(&["--frames", "many"]).is_err());
		assert!(run(&["--nonsense", "1"]).is_err());
		assert!(run(&["--renderer", "painted"]).is_err());
	}
}
