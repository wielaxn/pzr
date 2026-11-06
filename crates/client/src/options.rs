//! The command line of the client.

use std::path::PathBuf;

use pz_core::local_config::{oracle_install, repo_root};

use crate::scene::CanvasMemory;
use crate::views::RendererKind;

const SCENES_FOLDER: &str = "tools/oracle/screen_scenes";
/// The scene shown when none is named: the camera scene of the default start (the golden seed's spawn area), its
/// first shot.
pub const DEFAULT_SCENE: &str = "r_cam";
pub const DEFAULT_SIZE: (u32, u32) = (1280, 720);

/// Which GPU to draw on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AdapterChoice {
	/// The best hardware GPU that can draw to the window, else a software one.
	Automatic,
	/// Only a software implementation.
	SoftwareOnly,
	/// The GPU whose name contains this text (any case). The test harness pins its GPU this way.
	Named(String),
}

/// What the command line asked for.
#[derive(Debug, Clone)]
pub struct Options {
	pub scene: PathBuf,
	/// The shot of the scene to start from, by name; the first one when not given.
	pub shot: Option<String>,
	pub install: PathBuf,
	pub size: (u32, u32),
	pub adapter: AdapterChoice,
	/// Which view draws (`--renderer`).
	pub renderer: RendererKind,
	pub resizable: bool,
	/// Present without waiting for the display's refresh (the frame rate is then held near 60 by sleeping).
	pub no_vsync: bool,
	/// Stop after this many presented frames (the smoke test); 0 runs until the window is closed.
	pub frames: u64,
	/// Where to write the presented picture of the last frame as a PNG: the frame the run stops on, or the last one
	/// before the window is closed.
	pub capture: Option<PathBuf>,
	/// Where to write a small JSON report of the run (with the hash of the captured picture).
	pub report: Option<PathBuf>,
	/// How fast a held key pans the camera, in screen pixels a second.
	pub pan_speed: f64,
	/// Compare every picture the scene thread answers with the exact picture of its camera and count the differences (slow; for tests).
	pub check_exact: bool,
	/// Draw every canvas whole instead of drawing again the part of the held one that changed (slower; for measuring that gain).
	pub whole_canvases: bool,
	/// The sizes of the atlas and of the canvases: from the GPU and its free memory (`auto`), or fixed.
	pub canvas_memory: CanvasMemory,
	/// Where to write the timing log (`pzr-profile/1` lines) when the run ends.
	pub timing: Option<PathBuf>,
	/// The settings file (`pzr-settings.toml`); none reads no file.
	pub settings_file: Option<PathBuf>,
	/// `key=value` settings from the command line (`--set audio.mode=nosound`), in the order given.
	pub settings: Vec<String>,
}

/// What `--help` prints.
pub const USAGE: &str = "\
pz-client: the world in a window

  --scene NAME_OR_PATH   scene file (a name of tools/oracle/screen_scenes/, or a path); default r_cam
  --shot NAME            the shot of the scene to start from; default the first
  --install DIR          the game install to read (default: [install] oracle of .local/config.toml)
  --size WIDTHxHEIGHT    window size in pixels; default 1280x720
  --software             draw on a software Vulkan implementation only
  --adapter-name TEXT    draw on the GPU whose name contains TEXT
  --renderer NAME        the view that draws: vanilla (default) or enhanced (needs a build with --features enhanced)
  --no-vsync             do not wait for the display's refresh
  --fixed-size           the window cannot be resized
  --frames N             exit after N presented frames (smoke test)
  --capture FILE.png     write the picture of the last frame (the Nth, or the one before the window closes)
  --report FILE.json     write a JSON report of the run when it ends
  --pan-speed PIXELS     how fast a held key pans, in screen pixels a second (default 600)
  --check-exact          compare every picture shown with the exact picture of its camera, count the differences (slow, for tests)
  --whole-canvases       draw every canvas whole, never only the part of the held one that changed (slower, for measuring)
  --canvas-memory MODE   auto (default: from the GPU's texture limit and free video memory), full (8192 atlas, half a window of margin)
                         or reduced (4096 atlas, a quarter window); the picture is the same
  --timing FILE.jsonl    write the timing log (start-up steps, the steps of every drawn frame, a summary) when the run ends
  --settings FILE        read this settings file (pzr-settings.toml); default none
  --set KEY=VALUE        a setting for this run (audio.mode, audio.fmod_dir, audio.master_volume, a switch such as
                         fix-zoom-filter=false); repeatable
  --profile NAME         the render profile: faithful-cosmetic (default, the cleaner look), faithful (the stock picture,
                         what the parity harnesses force) or clean; shorthand for --set profile=NAME
  --credits              print the credit lines and exit

Sound is off unless the settings say otherwise (audio.mode = off, nosound, fallback, live or auto); the environment
variable PZR_AUDIO overrides the setting, and every tool and test sets it to nosound.

Keys: W A S D or the arrow keys pan, hold the left mouse button and move to drag, the wheel or + and - zoom,
R or Home resets the view, Escape quits.
";

impl Options {
	/// Whether the window shows a picture on every pass of the loop, drawn or not, as the smoke test counts frames. Without it an
	/// idle window rests until something happens.
	pub fn shows_every_pass(&self) -> bool {
		self.frames > 0
	}

	/// Whether the last frame has to be read back (a capture file or a report with its hash was asked for).
	pub fn capture_or_report(&self) -> bool {
		self.capture.is_some() || self.report.is_some()
	}

	/// Reads the command line (without the program name). `Ok(None)` means the help was asked for.
	pub fn parse(args: &[String]) -> Result<Option<Options>, String> {
		let mut scene = DEFAULT_SCENE.to_owned();
		let mut shot = None;
		let mut install = None;
		let mut size = DEFAULT_SIZE;
		let mut adapter = AdapterChoice::Automatic;
		let mut renderer = RendererKind::Vanilla;
		let mut resizable = true;
		let mut no_vsync = false;
		let mut frames = 0;
		let mut capture = None;
		let mut report = None;
		let mut timing = None;
		let mut pan_speed = crate::view::PAN_PIXELS_PER_SECOND;
		let mut check_exact = false;
		let mut whole_canvases = false;
		let mut canvas_memory = CanvasMemory::Auto;
		let mut settings_file = None;
		let mut settings = Vec::new();
		let mut rest = args.iter();
		while let Some(flag) = rest.next() {
			match flag.as_str() {
				"--help" | "-h" => return Ok(None),
				"--software" => adapter = AdapterChoice::SoftwareOnly,
				"--no-vsync" => no_vsync = true,
				"--fixed-size" => resizable = false,
				"--check-exact" => check_exact = true,
				"--whole-canvases" => whole_canvases = true,
				_ => {
					let value = rest.next().ok_or(format!("{flag} needs a value"))?;
					match flag.as_str() {
						"--scene" => scene = value.clone(),
						"--shot" => shot = Some(value.clone()),
						"--install" => install = Some(PathBuf::from(value)),
						"--size" => size = parse_size(value)?,
						"--adapter-name" => adapter = AdapterChoice::Named(value.clone()),
						"--renderer" => renderer = RendererKind::parse(value)?,
						"--frames" => frames = parse_count(flag, value)?,
						"--capture" => capture = Some(PathBuf::from(value)),
						"--report" => report = Some(PathBuf::from(value)),
						"--canvas-memory" => canvas_memory = CanvasMemory::parse(value)?,
						"--timing" => timing = Some(PathBuf::from(value)),
						"--pan-speed" => {
							pan_speed = value
								.parse()
								.map_err(|_| format!("--pan-speed needs a number, not {value:?}"))?
						}
						"--settings" => settings_file = Some(PathBuf::from(value)),
						"--set" => settings.push(value.clone()),
						"--profile" => settings.push(format!("profile={value}")),
						other => return Err(format!("unknown option {other}")),
					}
				}
			}
		}
		Ok(Some(Options {
			scene: scene_path(&scene),
			shot,
			install: match install {
				Some(path) => path,
				None => configured_install()?,
			},
			size,
			adapter,
			renderer,
			resizable,
			no_vsync,
			frames,
			capture,
			report,
			pan_speed,
			check_exact,
			whole_canvases,
			canvas_memory,
			timing,
			settings_file,
			settings,
		}))
	}
}

fn parse_count(flag: &str, text: &str) -> Result<u64, String> {
	text.parse()
		.map_err(|_| format!("{flag} needs a number, not {text:?}"))
}

fn parse_size(text: &str) -> Result<(u32, u32), String> {
	let bad = || format!("--size is WIDTHxHEIGHT, not {text:?}");
	let (width, height) = text.split_once('x').ok_or_else(bad)?;
	let number = |t: &str| t.parse::<u32>().ok().filter(|n| *n > 0).ok_or_else(bad);
	Ok((number(width)?, number(height)?))
}

/// A bare name is a file of the committed scene folder; anything with a `/` or a `.json` ending is a path.
fn scene_path(value: &str) -> PathBuf {
	if value.contains('/') || value.ends_with(".json") {
		return PathBuf::from(value);
	}
	repo_root()
		.join(SCENES_FOLDER)
		.join(format!("{value}.json"))
}

/// The `oracle` path of the `[install]` table of `.local/config.toml`.
fn configured_install() -> Result<PathBuf, String> {
	oracle_install().map_err(|e| format!("{e}; give --install DIR"))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn parse(args: &[&str]) -> Result<Option<Options>, String> {
		let owned: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
		Options::parse(&owned)
	}

	#[test]
	fn flags_are_read_with_their_values() {
		let options = parse(&[
			"--install",
			"/game",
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
		.unwrap()
		.unwrap();
		assert_eq!(options.scene, PathBuf::from("x.json"));
		assert_eq!(options.shot.as_deref(), Some("s"));
		assert_eq!(options.size, (800, 600));
		assert_eq!(options.frames, 3);
		assert_eq!(options.adapter, AdapterChoice::SoftwareOnly);
		assert!(options.no_vsync && !options.resizable);
	}

	#[test]
	fn the_renderer_defaults_to_vanilla_and_can_be_named() {
		let default = parse(&["--install", "/g"]).unwrap().unwrap();
		assert_eq!(default.renderer, RendererKind::Vanilla);
		let named = parse(&["--install", "/g", "--renderer", "enhanced"])
			.unwrap()
			.unwrap();
		assert_eq!(named.renderer, RendererKind::Enhanced);
		assert!(parse(&["--install", "/g", "--renderer", "x"]).is_err());
	}

	#[test]
	fn a_bare_scene_name_is_a_file_of_the_scene_folder() {
		let options = parse(&["--install", "/game", "--scene", "r_zoom"])
			.unwrap()
			.unwrap();
		assert!(
			options
				.scene
				.ends_with("tools/oracle/screen_scenes/r_zoom.json")
		);
		let default = parse(&["--install", "/game"]).unwrap().unwrap();
		assert!(default.scene.ends_with("screen_scenes/r_cam.json"));
	}

	#[test]
	fn the_adapter_can_be_named() {
		let options = parse(&["--install", "/g", "--adapter-name", "RTX"])
			.unwrap()
			.unwrap();
		assert_eq!(options.adapter, AdapterChoice::Named("RTX".to_owned()));
	}

	#[test]
	fn mistakes_are_reported() {
		assert!(parse(&["--install", "/g", "--size", "800"]).is_err());
		assert!(parse(&["--install", "/g", "--size", "0x5"]).is_err());
		assert!(parse(&["--install", "/g", "--nope", "1"]).is_err());
		assert!(parse(&["--install"]).is_err());
		assert!(parse(&["--install", "/g", "--frames", "x"]).is_err());
	}

	#[test]
	fn settings_flags_are_collected_in_order() {
		let options = parse(&[
			"--install",
			"/g",
			"--settings",
			"s.toml",
			"--set",
			"audio.mode=nosound",
			"--set",
			"audio.master_volume=0.5",
		])
		.unwrap()
		.unwrap();
		assert_eq!(options.settings_file, Some(PathBuf::from("s.toml")));
		assert_eq!(
			options.settings,
			["audio.mode=nosound", "audio.master_volume=0.5"]
		);
	}

	#[test]
	fn help_is_not_an_error() {
		assert!(parse(&["--help"]).unwrap().is_none());
	}
}
