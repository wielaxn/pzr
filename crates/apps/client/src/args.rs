//! The command line of the client, read with `clap`, and what it is turned into: the plain options the window runner takes, and the
//! client's own choices (which game to play beside the window).
//!
//! The flags keep their names and defaults (the harness scripts pass them); some start a game.

use std::net::SocketAddrV4;
use std::path::PathBuf;

use clap::Parser;
use pz_camera::logic::camera::PAN_PIXELS_PER_SECOND;
use pz_core::local_config::oracle_install;
use pz_render_shared::gpu::CanvasMemory;
use pz_render_window::logic::options::{AdapterChoice, DEFAULT_SCENE, Options, scene_path};
use pz_render_window::logic::renderer_kind::RendererKind;

use crate::logic::mode::{Mode, parse_address};

/// The account name of `--connect` when `--user` names none.
pub const DEFAULT_USER: &str = "pzr-player";
/// The password of `--connect` when `--password` names none.
pub const DEFAULT_PASSWORD: &str = "pzr";

/// The world in a window; with `--single-player` or `--connect`, a game to play in it.
///
/// Sound is off unless the settings say otherwise (audio.mode = off, nosound, fallback, live or auto); the environment variable PZR_AUDIO
/// overrides the setting, and every tool and test sets it to nosound. Keys: W A S D or the arrow keys pan (or walk the player), hold the
/// left mouse button and move to drag, the wheel or + and - zoom, R or Home resets the view, Escape quits.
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
	/// Do not wait for the display's refresh
	#[arg(long)]
	no_vsync: bool,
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
	/// Read this settings file (pzr-settings.toml)
	#[arg(long, value_name = "FILE")]
	settings: Option<PathBuf>,
	/// A setting for this run (audio.mode, audio.fmod_dir, audio.master_volume, a switch such as fix-zoom-filter=false); repeatable
	#[arg(long = "set", value_name = "KEY=VALUE")]
	settings_pairs: Vec<String>,
	/// The render profile: faithful-cosmetic (default, the cleaner look), faithful (the stock picture, what the parity harnesses force) or
	/// clean; shorthand for --set profile=NAME
	#[arg(long, value_name = "NAME")]
	profile: Option<String>,
	/// Print the credit lines and exit
	#[arg(long)]
	pub credits: bool,
	/// Play: a world of its own in this process with the player's character; the keys walk it, the camera follows
	#[arg(long, conflicts_with = "connect")]
	single_player: bool,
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
}

/// What a run is: the window's options and the game beside it.
#[derive(Debug, Clone)]
pub struct ClientRun {
	pub window: Options,
	pub mode: Mode,
	pub save: Option<PathBuf>,
	pub lua: bool,
	pub user: String,
	pub password: String,
}

impl Args {
	/// The plain options the plugins take. Fails when no install can be found.
	pub fn into_run(self) -> Result<ClientRun, String> {
		let mode = match (self.single_player, self.connect) {
			(_, Some(address)) => Mode::Connect(address),
			(true, None) => Mode::SinglePlayer,
			(false, None) => Mode::Viewer,
		};
		let adapter = match (self.software, self.adapter_name) {
			(true, _) => AdapterChoice::SoftwareOnly,
			(false, Some(name)) => AdapterChoice::Named(name),
			(false, None) => AdapterChoice::Automatic,
		};
		let mut settings = self.settings_pairs;
		settings.extend(self.profile.map(|name| format!("profile={name}")));
		let install = match self.install {
			Some(path) => path,
			None => oracle_install().map_err(|why| format!("{why}; give --install DIR"))?,
		};
		Ok(ClientRun {
			window: Options {
				scene: scene_path(&self.scene),
				shot: self.shot,
				install,
				size: self.size,
				adapter,
				renderer: self.renderer,
				resizable: !self.fixed_size,
				no_vsync: self.no_vsync,
				frames: self.frames,
				capture: self.capture,
				report: self.report,
				pan_speed: self.pan_speed,
				check_exact: self.check_exact,
				whole_canvases: self.whole_canvases,
				canvas_memory: self.canvas_memory,
				timing: self.timing,
				settings_file: self.settings,
				settings,
			},
			mode,
			save: self.save,
			lua: self.lua,
			user: self.user,
			password: self.password,
		})
	}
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
		assert_eq!(options.adapter, AdapterChoice::Automatic);
		assert_eq!(options.pan_speed, PAN_PIXELS_PER_SECOND);
		assert_eq!(options.canvas_memory, CanvasMemory::Auto);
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
	fn bad_values_and_unknown_flags_are_errors() {
		assert!(run(&["--size", "800"]).is_err());
		assert!(run(&["--frames", "many"]).is_err());
		assert!(run(&["--nonsense", "1"]).is_err());
		assert!(run(&["--connect", "not-an-address"]).is_err());
		assert!(run(&["--renderer", "painted"]).is_err());
	}
}
