//! The holder of the client's own commands: the command tree that stands behind the word `pzr` (`pz-client -nosound pzr play --hair Bald`).
//!
//! With no command the client starts as the stock does (logo, terms, main menu); a command starts one of our own modes, each with the options
//! that belong to it. The options every mode shares (the window, the settings, the logs) stand on the top level and are valid before and after
//! the command (`global`); the ones with an environment variable carry it as `PZR_<NAME>`. Plan `docs/plans/cli.md`, spec `spec/ui/command-line.md`.

use std::net::SocketAddrV4;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use pz_camera::logic::camera::PAN_PIXELS_PER_SECOND;
use pz_render_shared::gpu::CanvasMemory;
use pz_render_window::logic::options::DEFAULT_SCENE;
use pz_render_window::logic::renderer_kind::RendererKind;

use crate::logic::mode::parse_address;
use crate::play::player_look::DEFAULT_OUTFIT;

/// The name the program goes by in its usage text.
pub const PROGRAM_NAME: &str = "pz-client";
/// The account name of `connect` when `--user` names none.
pub const DEFAULT_USER: &str = "pzr-player";
/// The size of the window when `--window` names none.
const DEFAULT_WINDOW: &str = "1280x720";

const WINDOW_HEADING: &str = "Window";
const CAMERA_HEADING: &str = "Camera";
const MEASURING_HEADING: &str = "Measuring";

// pzr:ext D243 every command and option of ours stands behind the bare word pzr, in front of which only the stock's arguments are read
/// Our own commands and options (the stock's command line has no word for them); the stock's arguments stand in front of the word pzr
///
/// `pz-client -nosound pzr view r_zoom --frames 3`: the stock's arguments, the word `pzr`, a command, its options.
/// Without a command the client starts as the stock does: the logo, the terms, the main menu. Sound is on by default (audio.mode = auto: the
/// install's FMOD, else the fallback, else none); the stock word `-nosound` or the environment variable PZR_AUDIO=nosound turn it off for a
/// run, and every tool, test and agent run must use one of them. Keys of a world in a window: W A S D or the arrow keys pan (or walk the
/// player), hold the left mouse button and move to drag, the wheel or = and - zoom, R or Home resets the view, Escape quits.
#[derive(Parser, Debug)]
#[command(name = "pz-client", bin_name = "pz-client pzr", version, arg_required_else_help = true)]
pub struct Holder {
	#[command(flatten)]
	pub shared: SharedOptions,
	#[command(flatten)]
	pub window: WindowOptions,
	#[command(subcommand)]
	pub command: Option<Command>,
}

/// The commands: one start each.
#[derive(Subcommand, Debug)]
pub enum Command {
	/// Play alone: a world of its own in this process with the player's character; the keys walk it, the camera follows
	Play(PlayArgs),
	/// The scene viewer: the free camera over the world a scene file describes, no player
	View(ViewArgs),
	/// Play on a server: log in, walk the player the server holds, the camera follows it
	Connect(ConnectArgs),
	/// Print the credit lines and exit
	Credits,
	/// Play a key script (JSON lines, `tools/parity/player_motion/scripts.py`) from the start place it names, one update at a time, and exit
	Script(ScriptArgs),
	/// The settings of a run
	Settings(SettingsArgs),
	/// The modules of the data folder: list them, show one, enable or disable one, check the shipped files, read one from disk again
	#[command(arg_required_else_help = true)]
	Modules(pz_modules::cli::ModulesArgs),
	/// Restore the shipped module files that are missing or changed, from the release folder
	Repair(pz_modules::cli::RepairArgs),
	/// The normal start (logo, terms, main menu), with the input recorder on: every key, mouse move, click and wheel with the time of its frame is written under the cache folder, with
	/// the player's place and facing and the loot page's list each frame. Needs `-cachedir=DIR`. Play as always; close the game to end the recording
	Record(RecordArgs),
	/// Play a recording again with no window: the same events at the same frame times in the menu's Lua and the game, the loot page checked against the rule at every frame
	Replay(ReplayArgs),
}

/// The options of `record`.
#[derive(Args, Debug, Clone)]
pub struct RecordArgs {
	/// The folder of the recording (default: `Recordings/<seconds since 1970>` in the cache folder)
	#[arg(long, value_name = "DIR")]
	pub out: Option<PathBuf>,
}

/// How a replay times its frames.
#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplayTiming {
	/// The time of each frame as it was recorded (the page's 100 ms ticks fall where they did)
	Recorded,
	/// A fixed step of 1/60 s for each frame, the events at the same frame numbers
	Fixed,
}

/// The options of `replay`.
#[derive(Args, Debug, Clone)]
pub struct ReplayArgs {
	/// The folder of a recording (the one `record` made)
	pub recording: PathBuf,
	/// How the frames are timed
	#[arg(long = "frame-times", value_enum, default_value = "recorded")]
	pub frame_times: ReplayTiming,
	/// Wait between frames so that the replay takes the time the session took (the recorded times, as the owner played; without it the replay runs as fast as it can)
	#[arg(long)]
	pub realtime: bool,
	/// Where the replay keeps its copy of the cache folder and writes its report (default: a folder of the system's temporary files)
	#[arg(long, value_name = "DIR")]
	pub work: Option<PathBuf>,
}

impl Command {
	/// The options of the game of one's own that the command starts: `play`, and `script`, which plays a key script in such a game.
	pub fn own_game(&self) -> Option<&PlayArgs> {
		match self {
			Command::Play(play) => Some(play),
			Command::Script(script) => Some(&script.game),
			_ => None,
		}
	}
}

/// The options of every command: what a run reads and writes. Each can also be given as the environment variable `PZR_<NAME>`.
#[derive(Args, Debug)]
pub struct SharedOptions {
	/// A setting for this run; repeatable (the environment variable holds one pair a line). The stock game's own options as
	/// `option.NAME=VALUE` (`option.toggleToRun=true`, `option.server.PVP=false`, `option.sandbox.ZombieLore.Toughness=1`: the names of
	/// options.ini, the server ini and the sandbox variables), or the engine's own: any switch by its slug (`fix-zoom-filter=false`,
	/// `extra-3d-character=false`, `toggle-to-sneak=false`), a number (`number.extra-wall-clearance-tiles=0.2`), a key (`key.sneak=X`,
	/// `key.run="Left Shift,Right Shift"`), `audio.mode`, `audio.fmod_dir`, `audio.master_volume`, `profile`, `include`, `exclude`.
	/// `pzr settings list` prints them all
	#[arg(
		long = "set",
		global = true,
		value_name = "KEY=VALUE",
		env = "PZR_SET",
		value_delimiter = '\n'
	)]
	pub settings_pairs: Vec<String>,
	/// The render profile: faithful-cosmetic (default, the cleaner look), faithful (the stock picture, what the parity harnesses force) or
	/// clean; shorthand for --set profile=NAME
	#[arg(long, global = true, value_name = "NAME", env = "PZR_PROFILE")]
	pub profile: Option<String>,
	/// The game install to read (default: the working folder when it holds the game's jar and `media`, else [install] oracle of
	/// .local/config.toml)
	#[arg(long, global = true, value_name = "DIR", env = "PZR_INSTALL")]
	pub install: Option<PathBuf>,
	/// Read this settings file (pzr-settings.toml)
	#[arg(long, global = true, value_name = "FILE")]
	pub settings: Option<PathBuf>,
	/// The stock's client options file to read (and to write back), instead of `options.ini` of the cache folder (`-cachedir=`)
	#[arg(long, global = true, value_name = "FILE")]
	pub options: Option<PathBuf>,
	/// In a game: write a log of the player's positions to this file as the run goes (one JSON line for each update: the keys, the simulated
	/// and the drawn place, the collision facts and the camera; see docs/dev/running-the-client.md). Summarise it with
	/// tools/position_log_summary.py
	#[arg(long, global = true, value_name = "FILE.jsonl", env = "PZR_POSITION_LOG", help_heading = MEASURING_HEADING)]
	pub position_log: Option<PathBuf>,
	/// With --position-log: note only every Nth update (the first, then each Nth after it; 60 updates make a second)
	#[arg(long, global = true, value_name = "N", default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..), requires = "position_log", help_heading = MEASURING_HEADING)]
	pub position_log_every: u32,
	// pzr:ext D358 the bones of the player's pose (final matrices, the clips mixed, the twist angles) can be logged every update, for showing a pose bug from a live game
	/// In a game: write the bones of the player (the 35 final local and model matrices, each mixed clip with its weights, the twist angles) to
	/// `DIR/bones.jsonl`, one line for each update with the update number of `--position-log`'s rows (see docs/dev/running-the-client.md).
	/// Compare it with tools/parity/player_motion/bone_compare.py
	#[arg(long, global = true, value_name = "DIR", env = "PZR_BONE_LOG", help_heading = MEASURING_HEADING)]
	pub bone_log: Option<PathBuf>,
	/// With --bone-log: note only every Nth update (the first, then each Nth after it; 60 updates make a second)
	#[arg(long, global = true, value_name = "N", default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..), requires = "bone_log", help_heading = MEASURING_HEADING)]
	pub bone_every: u32,
	// pzr:ext D610 the could-see and can-see flags, the seen marks and the look of the played character's view can be logged every update of a script, for measuring how the view follows the character
	/// In a script run: write the flags of the played character's view (can-see, could-see, seen, over a box of squares round the start place) and its
	/// look at every update after the settle to `DIR/<scenario>.jsonl`, in the shape of the stock's vision probe (read it with
	/// tools/parity/vision_smooth/analyse.py)
	#[arg(long, global = true, value_name = "DIR", env = "PZR_FLAG_LOG", help_heading = MEASURING_HEADING)]
	pub flag_log: Option<PathBuf>,
	/// Write the frame trace (frame time and camera place of every pass, for measuring smoothness) when the run ends
	#[arg(long, global = true, value_name = "FILE.jsonl", env = "PZR_FRAME_TRACE", help_heading = MEASURING_HEADING)]
	pub frame_trace: Option<PathBuf>,
	/// Write the timing log (start-up steps, the steps of every drawn frame, a summary) when the run ends
	#[arg(long, global = true, value_name = "FILE.jsonl", help_heading = MEASURING_HEADING)]
	pub timing: Option<PathBuf>,
	/// Write a JSON report of the run when it ends
	#[arg(long, global = true, value_name = "FILE.json", help_heading = MEASURING_HEADING)]
	pub report: Option<PathBuf>,
}

/// The options of every command that opens a window.
#[derive(Args, Debug)]
pub struct WindowOptions {
	/// Window size in pixels
	#[arg(long, global = true, value_name = "WIDTHxHEIGHT", value_parser = parse_size, default_value = DEFAULT_WINDOW, env = "PZR_WINDOW", help_heading = WINDOW_HEADING)]
	pub window: (u32, u32),
	/// Do not wait for the display's refresh (the frame rate is then held only by --fps-limit)
	#[arg(long, global = true, env = "PZR_NO_VSYNC", help_heading = WINDOW_HEADING)]
	pub no_vsync: bool,
	/// The most frames a second (0: none; with vertical sync the display's rate decides, without it the loop runs as fast as the pictures
	/// come)
	#[arg(long, global = true, value_name = "N", default_value_t = 0, env = "PZR_FPS_LIMIT", help_heading = WINDOW_HEADING)]
	pub fps_limit: u32,
	/// The window cannot be resized
	#[arg(long, global = true, help_heading = WINDOW_HEADING)]
	pub fixed_size: bool,
	/// Draw on a software Vulkan implementation only
	#[arg(long, global = true, help_heading = WINDOW_HEADING)]
	pub software: bool,
	/// Draw on the GPU whose name contains TEXT
	#[arg(long, global = true, value_name = "TEXT", help_heading = WINDOW_HEADING)]
	pub adapter_name: Option<String>,
	/// The view that draws: vanilla (default) or enhanced (needs a build with --features enhanced)
	#[arg(long, global = true, value_name = "NAME", value_parser = RendererKind::parse, default_value = "vanilla", help_heading = WINDOW_HEADING)]
	pub renderer: RendererKind,
	/// Exit after N presented frames (smoke test)
	#[arg(long, global = true, value_name = "N", default_value_t = 0, help_heading = WINDOW_HEADING)]
	pub frames: u64,
	/// Write the picture of the last frame (the Nth, or the one before the window closes)
	#[arg(long, global = true, value_name = "FILE.png", help_heading = WINDOW_HEADING)]
	pub capture: Option<PathBuf>,
	/// Let an idle window rest: with nothing changed on the screen, wait for events and present nothing (default: present every pass, paced
	/// by the display)
	#[arg(long, global = true, help_heading = WINDOW_HEADING)]
	pub idle_rest: bool,
	/// How fast a held key pans, in screen pixels a second
	#[arg(long, global = true, value_name = "PIXELS", default_value_t = PAN_PIXELS_PER_SECOND, help_heading = CAMERA_HEADING)]
	pub pan_speed: f64,
	/// The zoom levels as percentages, `;` between them (`50;75;125;150;175;200` is a fresh install's list); 100 is always added. Default: all
	/// ten levels, 25 to 250
	#[arg(long, global = true, value_name = "LIST", help_heading = CAMERA_HEADING)]
	pub zoom_levels: Option<String>,
	/// Switch the zoom off: it stays at 1.0
	#[arg(long, global = true, help_heading = CAMERA_HEADING)]
	pub no_zoom: bool,
	/// Let the camera pick the zoom: zoomed in indoors, zoomed out outdoors
	#[arg(long, global = true, help_heading = CAMERA_HEADING)]
	pub auto_zoom: bool,
	/// Switch the pan toward the mouse while aiming off (the aim input is the left control key or the right mouse button)
	#[arg(long, global = true, help_heading = CAMERA_HEADING)]
	pub no_aim_pan: bool,
	/// Compare every picture shown with the exact picture of its camera, count the differences (slow, for tests)
	#[arg(long, global = true, help_heading = MEASURING_HEADING)]
	pub check_exact: bool,
	/// Draw every canvas whole, never only the part of the held one that changed (slower, for measuring)
	#[arg(long, global = true, help_heading = MEASURING_HEADING)]
	pub whole_canvases: bool,
	/// auto (default: from the GPU's texture limit and free video memory), full (8192 atlas, half a window of margin) or reduced (4096 atlas,
	/// a quarter window); the picture is the same
	#[arg(long, global = true, value_name = "MODE", value_parser = CanvasMemory::parse, default_value = "auto", help_heading = MEASURING_HEADING)]
	pub canvas_memory: CanvasMemory,
}

/// The scene viewer.
#[derive(Args, Debug)]
pub struct ViewArgs {
	/// Scene file: a name of tools/oracle/screen_scenes/, or a path
	#[arg(value_name = "SCENE", default_value = DEFAULT_SCENE)]
	pub scene: String,
	/// The shot of the scene to start from (default: the first)
	#[arg(long, value_name = "NAME")]
	pub shot: Option<String>,
}

/// A game of one's own: the scene's shot gives the place, the rest the character and the world's files.
#[derive(Args, Debug)]
pub struct PlayArgs {
	/// Scene file whose shot gives the start place: a name of tools/oracle/screen_scenes/, or a path
	#[arg(long, value_name = "NAME_OR_PATH", default_value = DEFAULT_SCENE)]
	pub scene: String,
	/// The shot of the scene to start from (default: the first)
	#[arg(long, value_name = "NAME")]
	pub shot: Option<String>,
	/// The world save folder to read, and to save back to on exit
	#[arg(long, value_name = "DIR")]
	pub save: Option<PathBuf>,
	/// Boot the shipped Lua of the install
	#[arg(long)]
	pub lua: bool,
	#[command(flatten)]
	pub animation: AnimationArgs,
	/// The outfit the player is dressed in (a name of the install's clothing file). The default is `Generic01`, the everyday outfit of the
	/// game's ordinary people, until character creation exists
	#[arg(long, value_name = "NAME", default_value = DEFAULT_OUTFIT, conflicts_with = "no_outfit")]
	pub outfit: String,
	/// Draw the player unclothed (the plain skin of the body model)
	#[arg(long)]
	pub no_outfit: bool,
	// pzr:ext D170 test switches --makeup, --hair and --female choose the character's make-up, hair style and sex; the stock does it in character creation
	/// A test switch: wear these make-up items after the outfit (names of the shipped table `MakeUpDefinitions.makeup`, such as `LipsRed` or
	/// `FullFaceClown1`), comma separated; two at one body location leave the last. An unknown name lists the names
	#[arg(long, value_name = "NAME[,NAME...]", value_delimiter = ',')]
	pub makeup: Vec<String>,
	/// A test switch: the hair style of the character (a name of the install's list for the body's sex; `Bald` for none)
	#[arg(long, value_name = "NAME")]
	pub hair: Option<String>,
	/// A test switch: a woman's body, hair list and outfit entry instead of the fixed man's
	#[arg(long)]
	pub female: bool,
}

/// Whether the played character is animated, in a game of one's own and in a session.
#[derive(Args, Debug)]
pub struct AnimationArgs {
	/// Do not load the animation data (the action groups and animation sets of the player, 0.1 s) and do not animate the player
	#[arg(long)]
	pub no_animation: bool,
}

/// A session on a server.
#[derive(Args, Debug)]
pub struct ConnectArgs {
	/// The server's address
	#[arg(value_name = "IP:PORT", value_parser = parse_address)]
	pub address: SocketAddrV4,
	/// The account name
	#[arg(long, value_name = "NAME", default_value = DEFAULT_USER)]
	pub user: String,
	/// The password (default: the stock word `+password`, else a fixed one)
	#[arg(long, value_name = "TEXT")]
	pub password: Option<String>,
	#[command(flatten)]
	pub animation: AnimationArgs,
}

/// A key script played in a single-player game.
#[derive(Args, Debug)]
pub struct ScriptArgs {
	/// The key script (JSON lines); the same file drives the stock replay of the player-motion harness
	#[arg(value_name = "FILE.jsonl")]
	pub file: PathBuf,
	/// Leave when the script ends (the only way a script runs for now; the flag makes a command line say so)
	#[arg(long)]
	pub then_exit: bool,
	/// With a window (--capture or --frames): run one update a frame with the script's keys and hold the world after script update N (the first
	/// update after the settle is 0), so --capture writes the picture of that update
	#[arg(long, value_name = "N")]
	pub step_to: Option<u64>,
	// pzr:ext D358 a script run can dump its bones at the updates the script's head names, one file each, in the stock agent's shape
	/// Write the player's bones at the updates the script's first line names (`"shots":[90]`), one file `<name>_<update>.json` each in the shape of
	/// the stock agent's bone dumps, into DIR (the update is counted from the first update after the settle, as the stock's files are)
	#[arg(long, value_name = "DIR", conflicts_with = "bone_log")]
	pub bone_dump: Option<PathBuf>,
	#[command(flatten)]
	pub game: PlayArgs,
}

/// The settings commands.
#[derive(Args, Debug)]
pub struct SettingsArgs {
	#[command(subcommand)]
	pub action: SettingsAction,
}

/// What to do with the settings.
#[derive(Subcommand, Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
	/// Print every setting in two sections and exit: the stock game's options (the files they come from, their values) and the engine's own
	/// (switches with their kind and value in each profile, numbers, keys), each with a line of what it does
	List,
}

pub fn parse_size(text: &str) -> Result<(u32, u32), String> {
	let bad = || format!("WIDTHxHEIGHT, not {text:?}");
	let (width, height) = text.split_once('x').ok_or_else(bad)?;
	let number = |t: &str| t.parse::<u32>().ok().filter(|n| *n > 0).ok_or_else(bad);
	Ok((number(width)?, number(height)?))
}
