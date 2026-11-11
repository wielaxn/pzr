//! Writes the engine side of the harness `ui_draw`.
//!
//!     cargo run -p pz-client --release --example ui_draw_probe -- [options]
//!
//!     --install DIR    the game install whose Lua is booted (default: `[install] oracle` of `.local/config.toml`)
//!     --list FILE      the surface list (default `.local/lua-api/surface.txt`)
//!     --probes DIR     the folder of the probe scripts (default `tests/oracle/ui/probes`)
//!     --scripts A,B    the script names to run, without the folder (default: the drawing scripts of `DRAW_SCRIPTS`; `none` runs no script)
//!     --size WxH       the window size (default 1280x720)
//!     --out DIR        where `mod_output.jsonl` and `shots/` go (default `ui_draw` in `$PZR_ENGINE_OUT`, else `.local/engine`)
//!     --menu-frames N  also write the picture of the main menu after N idle frames, as `shots/main_menu.png` (default: not)
//!     --language CODE  the option `language` (default EN): the texts and the fonts of that language folder
//!     --background F   with --menu-frames: also paint that menu frame over the picture F (a PNG of the window's size, the stock's menu without its
//!                      interface) and write it as `shots/main_menu_over_background.png`; only the interface layer then differs from the stock.
//!                      `stock` takes the newest `main_menu_background.png` of the stock's menu runs of this size under `.local/ui`
//!
//! Boots the client role of the Lua host to the main menu, then runs the probe scripts of the oracle on it frame by frame with the runner
//! `tests/oracle/ui/engine_runner.lua`, and paints every frame with the interface painter (the clip a frame leaves on outlives it, so every frame is
//! painted in order). A script's `P.shot(name)` writes the painted picture of that frame to `shots/<name>.png`. The rows go to `mod_output.jsonl` in the
//! stock probe mod's format, so `tests/oracle/ui/check_B.py` reads the folder as it reads a run of the stock.

use std::path::PathBuf;
use std::process::ExitCode;

use pz_core::local_config::{oracle_install, repo_root};
use pz_lua::Value;
use pz_lua_api::{ClientStart, LuaHost};
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_ui::UiScreen;

const ENGINE_OUT_VARIABLE: &str = "PZR_ENGINE_OUT";
const DEFAULT_ENGINE_OUT: &str = ".local/engine";
const OUT_FOLDER: &str = "ui_draw";
const OUT_FILE: &str = "mod_output.jsonl";
const SHOT_FOLDER: &str = "shots";
const DEFAULT_PROBES: &str = "tests/oracle/ui/probes";
/// The recorded runs of the stock client, and the picture of its menu without its interface that a run holds.
const STOCK_RUNS: &str = ".local/ui";
const STOCK_BACKGROUND: &str = "stock";
const STOCK_BACKGROUND_FILE: &str = "main_menu_background.png";
/// The runner of the scripts.
const RUNNER: &str = include_str!("../../../../tests/oracle/ui/engine_runner.lua");
/// The scripts that draw: rectangles, textures, lines, text, the clip, the order of the roots and the stages, and the two pictures of the element
/// tree's rows (the clip of children and the geometry of the draw helpers).
const DRAW_SCRIPTS: [&str; 13] = [
	"B_alpha_blend.lua",
	"B_draw_primitives.lua",
	"B_draw_offset.lua",
	"B_line_polygon.lua",
	"B_stencil_clip.lua",
	"B_stencil_scroll.lua",
	"B_stencil_leak.lua",
	"B_text_draw.lua",
	"B_scale_filter.lua",
	"B_render_order.lua",
	"B_font_missing_glyph.lua",
	"A_tree_clip.lua",
	"A_tree_draw_geometry.lua",
];
/// The time between two frames, in milliseconds (60 frames a second).
const FRAME_MS: f64 = 1000.0 / 60.0;
/// The most frames a run may take; a probe that never ends stops here.
const MAX_FRAMES: u32 = 20_000;
/// The frames of the menu that run before the first script starts, so the menu is idle.
const SETTLE_FRAMES: u32 = 30;

struct Options {
	install: Option<PathBuf>,
	list: Option<PathBuf>,
	probes: PathBuf,
	scripts: Vec<String>,
	size: (u32, u32),
	out: Option<PathBuf>,
	menu_frames: Option<u32>,
	background: Option<String>,
	language: Option<String>,
}

fn parse_size(text: &str) -> Result<(u32, u32), String> {
	let (width, height) = text.split_once('x').ok_or("a size is WIDTHxHEIGHT")?;
	Ok((
		width.parse().map_err(|_| "a size is WIDTHxHEIGHT")?,
		height.parse().map_err(|_| "a size is WIDTHxHEIGHT")?,
	))
}

fn parse_options() -> Result<Options, String> {
	let mut options = Options {
		install: None,
		list: None,
		probes: repo_root().join(DEFAULT_PROBES),
		scripts: DRAW_SCRIPTS.iter().map(|s| (*s).to_owned()).collect(),
		size: (1280, 720),
		out: None,
		menu_frames: None,
		background: None,
		language: None,
	};
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		let value = args.next().ok_or(format!("{flag} needs a value"))?;
		match flag.as_str() {
			"--install" => options.install = Some(PathBuf::from(value)),
			"--list" => options.list = Some(PathBuf::from(value)),
			"--probes" => options.probes = PathBuf::from(value),
			"--scripts" if value == "none" => options.scripts.clear(),
			"--scripts" => options.scripts = value.split(',').map(str::to_owned).collect(),
			"--size" => options.size = parse_size(&value)?,
			"--out" => options.out = Some(PathBuf::from(value)),
			"--background" => options.background = Some(value),
			"--language" => options.language = Some(value),
			"--menu-frames" => {
				options.menu_frames =
					Some(value.parse().map_err(|_| "--menu-frames needs a number")?)
			}
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok(options)
}

fn default_out() -> PathBuf {
	let folder =
		std::env::var(ENGINE_OUT_VARIABLE).unwrap_or_else(|_| DEFAULT_ENGINE_OUT.to_owned());
	PathBuf::from(folder).join(OUT_FOLDER)
}

/// Gives the runner the scripts to run: `PZR_SCRIPTS = { {name = ..., text = ...}, ... }`.
fn hand_over_scripts(
	host: &LuaHost,
	options: &Options,
) -> Result<(), String> {
	let lua = host.lua();
	let list = lua.create_table();
	for (position, name) in options.scripts.iter().enumerate() {
		let path = options.probes.join(name);
		let text = std::fs::read_to_string(&path)
			.map_err(|why| format!("cannot read {}: {why}", path.display()))?;
		let entry = lua.create_table();
		entry.set_str("name", &Value::text(name)).map_err(|e| e.to_string())?;
		entry.set_str("text", &Value::text(&text)).map_err(|e| e.to_string())?;
		list.set(&Value::Number((position + 1) as f64), &Value::Table(entry))
			.map_err(|e| e.to_string())?;
	}
	lua.globals().set_str("PZR_SCRIPTS", &Value::Table(list)).map_err(|e| e.to_string())
}

fn is_done(host: &LuaHost) -> bool {
	host.lua().globals().get_str("PZR_DONE").ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

/// The names of the pictures the scripts asked for in the frame that just ran.
fn requested_shots(host: &LuaHost) -> Vec<String> {
	let names = host.lua().eval("return PZR_TAKE_SHOTS()", "=ui-draw-shots").ok();
	let text = names.and_then(|values| values.first().and_then(Value::as_text)).unwrap_or_default();
	text.lines().filter(|line| !line.is_empty()).map(str::to_owned).collect()
}

/// The PNG to paint the menu over: the file named, or for `stock` the newest picture of the stock's menu without its interface at this size.
fn background_picture(
	wanted: &str,
	size: (u32, u32),
) -> Result<PathBuf, String> {
	if wanted != STOCK_BACKGROUND {
		return Ok(PathBuf::from(wanted));
	}
	let runs = repo_root().join(STOCK_RUNS);
	let prefix = format!("menu-{}x{}-", size.0, size.1);
	let mut folders: Vec<PathBuf> = std::fs::read_dir(&runs)
		.map_err(|e| format!("cannot read {}: {e}", runs.display()))?
		.flatten()
		.map(|entry| entry.path())
		.filter(|path| {
			path.file_name().is_some_and(|name| name.to_string_lossy().starts_with(&prefix))
		})
		.collect();
	folders.sort();
	folders
		.iter()
		.rev()
		.map(|folder| folder.join(SHOT_FOLDER).join(STOCK_BACKGROUND_FILE))
		.find(|path| path.is_file())
		.ok_or_else(|| {
			format!(
				"no stock menu run of {}x{} with {STOCK_BACKGROUND_FILE} under {}",
				size.0,
				size.1,
				runs.display()
			)
		})
}

/// Paints the menu frame over the picture in the PNG `path`.
fn paint_over_background(
	screen: &mut UiScreen,
	host: &LuaHost,
	frame: &pz_render_ui::UiFrame,
	path: &std::path::Path,
) -> Result<(), String> {
	let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let image = pz_render_ui::decode_png(&bytes).map_err(|e| e.to_string())?;
	let background = pz_render_shared::output::Picture {
		width: image.width,
		height: image.height,
		rgba: image.pixels,
	};
	screen.paint_over(frame, &host.textures(), &background);
	Ok(())
}

/// Writes the picture on the screen as a PNG.
fn write_png(
	screen: &UiScreen,
	path: &std::path::Path,
) -> Result<(), String> {
	let picture = screen.read_back().map_err(|e| e.to_string())?;
	std::fs::write(path, picture.to_png()?)
		.map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn run(options: &Options) -> Result<(), String> {
	let install = match &options.install {
		Some(path) => path.clone(),
		None => oracle_install()?,
	};
	let mut start = ClientStart::default();
	start.resolution.new_width = options.size.0;
	start.resolution.new_height = options.size.1;
	if let Some(language) = &options.language {
		start.set_option("language", language)?;
	}
	let host = LuaHost::boot_client(&install, options.list.as_deref(), &start)?;
	let out = options.out.clone().unwrap_or_else(default_out);
	let shots = out.join(SHOT_FOLDER);
	std::fs::create_dir_all(&shots).map_err(|e| format!("cannot make {}: {e}", shots.display()))?;
	let context = GpuContext::open(AdapterPreference::Automatic).map_err(|e| e.to_string())?;
	let mut screen = UiScreen::new(&context, options.size);
	let mut frame = 0u32;
	let mut shots_written = 0usize;
	let mut menu_frame = pz_render_ui::UiFrame::default();
	for _ in 0..SETTLE_FRAMES.max(options.menu_frames.unwrap_or(0)) {
		frame += 1;
		host.run_menu_frame(f64::from(frame) * FRAME_MS)?;
		menu_frame = host.take_frame();
		screen.paint(&menu_frame, &host.textures());
	}
	if options.menu_frames.is_some() {
		write_png(&screen, &shots.join("main_menu.png"))?;
		shots_written += 1;
		if let Some(wanted) = &options.background {
			let path = background_picture(wanted, options.size)?;
			paint_over_background(&mut screen, &host, &menu_frame, &path)?;
			write_png(&screen, &shots.join("main_menu_over_background.png"))?;
			shots_written += 1;
		}
	}
	hand_over_scripts(&host, options)?;
	host.lua().exec(RUNNER, "=ui-draw-runner").map_err(|e| e.to_string())?;
	while !is_done(&host) && frame < MAX_FRAMES {
		frame += 1;
		let report = host.run_menu_frame(f64::from(frame) * FRAME_MS)?;
		for error in &report.event_errors {
			eprintln!("event error: {} {}", error.message, error.stack);
		}
		screen.paint(&host.take_frame(), &host.textures());
		for name in requested_shots(&host) {
			write_png(&screen, &shots.join(format!("{name}.png")))?;
			shots_written += 1;
		}
	}
	let rows = host
		.lua()
		.eval("return PZR_OUTPUT()", "=ui-draw-output")
		.map_err(|e| e.to_string())?
		.first()
		.and_then(Value::as_text)
		.ok_or("the runner gave no output")?;
	std::fs::write(out.join(OUT_FILE), format!("{rows}\n")).map_err(|e| e.to_string())?;
	println!(
		"{} scripts, {} frames, {} pictures, {} callback errors; wrote {}",
		options.scripts.len(),
		frame,
		shots_written,
		host.callback_errors().len(),
		out.display()
	);
	for error in host.callback_errors().iter().take(3) {
		println!("callback error: {}", error.lines().next().unwrap_or_default());
	}
	Ok(())
}

fn main() -> ExitCode {
	match parse_options().and_then(|options| run(&options)) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("ui_draw_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
