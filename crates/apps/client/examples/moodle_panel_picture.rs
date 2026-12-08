//! Paints the moodle panel offscreen over the client's main menu (no window, no sound) and writes one picture of the whole screen for each case: the engine side of the
//! comparison of the panel with the stock's captures (task DANGER-6, `spec/ui/body-and-moodles.md` section 6).
//!
//!     cargo run -p pz-client --release --example moodle_panel_picture -- --out DIR --case NAME=KIND:LEVEL,KIND:LEVEL ... [--size WxH] [--frames N] [--moodle-size N] [--pointer X,Y]
//!
//! A case is a name and the moodle levels the panel is fed (`KIND` is the enum name of a moodle: `BLEEDING`, `INJURED`, `HAS_A_COLD`); `NAME.png` is the picture after `--frames`
//! frames (default 90: the slots have slid into place and the wiggle is over). `--moodle-size` sets the option `moodleSize` (1 to 6) before the first case; `--pointer` puts the pointer at a window pixel (the tooltip of the slot under it shows).

use std::path::PathBuf;
use std::process::ExitCode;

use pz_core::local_config::oracle_install;
use pz_lua_api::{ClientStart, LuaHost, MoodleKind, MoodleLevels};
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_ui::UiScreen;

const FRAME_MS: f64 = 1000.0 / 60.0;
const DEFAULT_SIZE: (u32, u32) = (1280, 720);
const DEFAULT_FRAMES: u32 = 90;
const SETTLE_FRAMES: u32 = 60;
/// The Lua that puts the first player's moodle panel in the root list and shows it, as the game screen does.
const SHOW_PANEL: &str =
	"local panel = UIManager.getMoodleUI(0) panel:setVisible(true) UIManager.AddUI(panel)";

struct Case {
	name: String,
	levels: MoodleLevels,
}

struct Options {
	out: PathBuf,
	size: (u32, u32),
	frames: u32,
	cases: Vec<Case>,
	moodle_size: Option<u32>,
	pointer: Option<(f32, f32)>,
}

fn parse_levels(text: &str) -> Result<MoodleLevels, String> {
	let mut levels = MoodleLevels::default();
	for part in text.split(',').filter(|part| !part.is_empty()) {
		let (name, level) = part.split_once(':').ok_or(format!("`{part}` is not KIND:LEVEL"))?;
		let kind = MoodleKind::from_enum_name(name).ok_or(format!("`{name}` is no moodle"))?;
		levels.set(kind, level.parse().map_err(|_| format!("`{level}` is no level"))?);
	}
	Ok(levels)
}

fn parse_options() -> Result<Options, String> {
	let mut options = Options {
		out: PathBuf::from("."),
		size: DEFAULT_SIZE,
		frames: DEFAULT_FRAMES,
		cases: Vec::new(),
		moodle_size: None,
		pointer: None,
	};
	let mut arguments = std::env::args().skip(1);
	while let Some(argument) = arguments.next() {
		let mut value = || arguments.next().ok_or(format!("{argument} needs a value"));
		match argument.as_str() {
			"--out" => options.out = PathBuf::from(value()?),
			"--size" => {
				let text = value()?;
				let (width, height) = text.split_once('x').ok_or("--size is WxH")?;
				options.size = (
					width.parse().map_err(|_| "bad width")?,
					height.parse().map_err(|_| "bad height")?,
				);
			}
			"--frames" => options.frames = value()?.parse().map_err(|_| "bad --frames")?,
			"--moodle-size" => {
				options.moodle_size = Some(value()?.parse().map_err(|_| "bad size")?)
			}
			"--pointer" => {
				let text = value()?;
				let (x, y) = text.split_once(',').ok_or("--pointer is X,Y")?;
				options.pointer = Some((
					x.parse().map_err(|_| "bad pointer x")?,
					y.parse().map_err(|_| "bad pointer y")?,
				));
			}
			"--case" => {
				let text = value()?;
				let (name, levels) = text.split_once('=').ok_or("--case is NAME=KIND:LEVEL,...")?;
				options.cases.push(Case {
					name: name.to_owned(),
					levels: parse_levels(levels)?,
				});
			}
			other => return Err(format!("unknown argument {other}")),
		}
	}
	Ok(options)
}

fn start_with(options: &Options) -> ClientStart {
	let mut start = ClientStart::default();
	start.resolution.new_width = options.size.0;
	start.resolution.new_height = options.size.1;
	start
}

fn run(options: &Options) -> Result<(), String> {
	let install = oracle_install()?;
	let host = LuaHost::boot_client(&install, None, &start_with(options))?;
	std::fs::create_dir_all(&options.out).map_err(|e| e.to_string())?;
	let context = GpuContext::open(AdapterPreference::Automatic).map_err(|e| e.to_string())?;
	let mut screen = UiScreen::new(&context, options.size);
	let mut tick = 0u32;
	let mut frames = |host: &LuaHost, screen: &mut UiScreen, count: u32| -> Result<(), String> {
		for _ in 0..count {
			tick += 1;
			host.run_frame(f64::from(tick) * FRAME_MS)?;
			let frame = host.take_frame();
			screen.paint(&frame, &host.textures());
		}
		Ok(())
	};
	frames(&host, &mut screen, SETTLE_FRAMES)?;
	host.lua().exec(SHOW_PANEL, "=moodle-picture").map_err(|e| e.to_string())?;
	if let Some(size) = options.moodle_size {
		host.lua()
			.exec(&format!("getCore():setOptionMoodleSize({size})"), "=moodle-picture-size")
			.map_err(|e| e.to_string())?;
	}
	if let Some((x, y)) = options.pointer {
		host.with_input(|input| input.move_pointer(x, y));
	}
	for case in &options.cases {
		host.client().moodle_levels.set(Some(MoodleLevels::default()));
		frames(&host, &mut screen, SETTLE_FRAMES)?;
		host.client().moodle_levels.set(Some(case.levels));
		frames(&host, &mut screen, options.frames)?;
		let picture = screen.read_back().map_err(|e| e.to_string())?;
		let png = picture.to_png().map_err(|e| e.to_string())?;
		let path = options.out.join(format!("{}.png", case.name));
		pz_render_shared::output::write_png_file(&path, &png).map_err(|e| e.to_string())?;
		println!("{}", path.display());
	}
	Ok(())
}

fn main() -> ExitCode {
	match parse_options().and_then(|options| run(&options)) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("moodle_panel_picture: {message}");
			ExitCode::FAILURE
		}
	}
}
