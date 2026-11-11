//! Runs the main menu headless with scripted input and writes what it showed: the headless counterpart of `pz-client --menu` with a mouse and a keyboard.
//!
//!     cargo run -p pz-client --release --example menu_input_probe -- --script FILE.jsonl [options]
//!
//!     --script FILE    the input script: one JSON object a line, `{"frame": N, "do": ACTION, ...}`, in frame order (frames count from the first frame after the menu settled)
//!     --install DIR    the game install whose Lua is booted (default: `[install] oracle` of `.local/config.toml`)
//!     --size WxH       the window size (default 1280x720)
//!     --out DIR        where the pictures and `report.jsonl` go (default `menu_input` in `$PZR_ENGINE_OUT`, else `.local/engine`)
//!     --frames N       the frames to run after the settling (default: the last frame of the script plus 10)
//!     --cache DIR      a scratch cache folder: it is made with the profile of the stock's oracle (`options.ini`), `--keys FILE` is copied to its `Lua/keysB42.ini`, the menu reads
//!                      the options from it and the options screen writes them there; at the end `client_options.ini` and `client.log` are written to `--out`
//!     --keys FILE      a key bindings file the cache folder starts with (the stock's `keysB42.ini`)
//!     --background DIR a folder with the stock's pictures of its menu without the interface (`NAME_background.png`): a `shot` named NAME is painted over that picture;
//!                      `stock` takes the `shots` folder of the newest stock run of the options screen under `.local/ui` (`options*-*`)
//!
//! Actions: `resize` (`width`, `height`: the window's new size: the host is told, the screen of pictures is made again at that size, and the Lua lays its screens out again),
//! `move` (`x`, `y`: the pointer's window pixel), `down` and `up` (`button`: 0 left, 1 right, 2 middle), `wheel` (`notches`), `key_down` and `key_up`
//! (`key`: the stock's key name, `ESCAPE`, `A`), `type` (`text`), `lua` (`chunk`: Lua to run in the client's VM), `shot` (`name`: writes `NAME.png`, the picture of the frame), `report` (`name`: a row
//! of `report.jsonl` with the root elements and what the interface did with the pointer). The input reaches the interface as the events a window gives
//! (the `HostInput` of the Lua host), at the start of the named frame.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use pz_core::local_config::{oracle_install, repo_root};
use pz_lua::Value;
use pz_lua_api::{ClientStart, LuaHost, key_code_of_name};

use pz_options::{ClientOptionsStore, OptionFiles, load_options, parse_option_overrides};
use pz_render_shared::gpu::{AdapterPreference, GpuContext};
use pz_render_ui::UiScreen;

const ENGINE_OUT_VARIABLE: &str = "PZR_ENGINE_OUT";
const DEFAULT_ENGINE_OUT: &str = ".local/engine";
const OUT_FOLDER: &str = "menu_input";
const FRAME_MS: f64 = 1000.0 / 60.0;
/// The frames of the menu that run before the script's frame 0, so the menu is idle.
const SETTLE_FRAMES: u32 = 60;
/// The frames that run after the last action of the script, unless `--frames` says another number.
const TAIL_FRAMES: u32 = 10;
/// What a `report` row lists: the root elements, back to front, with their name and whether they are visible, and the buttons of the main menu
/// that show the pointer is over them.
const REPORT_CHUNK: &str = r#"
local rows = {}
local roots = UIManager.getUI()
for i = 0, roots:size() - 1 do
	local root = roots:get(i)
	rows[#rows + 1] = tostring(root:getUIName()) .. (root:isVisible() and "" or " (hidden)")
end
return table.concat(rows, "|")
"#;

/// What a `report` row lists besides the roots: the position and size of every element of the interface, depth first, at most six levels, as
/// `depth:name(hidden)@x,y,width,height` in window pixels (the same text the stock's probe `U5_menu_geometry.lua` writes).
const GEOMETRY_CHUNK: &str = r#"
local MAX_DEPTH = 6
local rows = {}
local function describe(element, depth)
	local t = element:getTable()
	local name = (t ~= nil and t.Type ~= nil) and tostring(t.Type) or "?"
	rows[#rows + 1] = depth .. ":" .. name .. (element:isVisible() and "" or "(hidden)") .. "@" .. element:getAbsoluteX() .. "," .. element:getAbsoluteY() .. "," .. element:getWidth() .. "," .. element:getHeight()
	if depth < MAX_DEPTH then
		local children = element:getControls()
		for i = 0, (children ~= nil and children:size() or 0) - 1 do describe(children:get(i), depth + 1) end
	end
end
local roots = UIManager.getUI()
for i = 0, roots:size() - 1 do describe(roots:get(i), 0) end
return table.concat(rows, "|")
"#;

#[derive(Clone)]
struct Options {
	script: PathBuf,
	install: Option<PathBuf>,
	size: (u32, u32),
	out: Option<PathBuf>,
	frames: Option<u32>,
	cache: Option<PathBuf>,
	keys: Option<PathBuf>,
	background: Option<PathBuf>,
}

fn parse_options() -> Result<Options, String> {
	let mut options = Options {
		script: PathBuf::new(),
		install: None,
		size: (1280, 720),
		out: None,
		frames: None,
		cache: None,
		keys: None,
		background: None,
	};
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		let value = args.next().ok_or(format!("{flag} needs a value"))?;
		match flag.as_str() {
			"--script" => options.script = PathBuf::from(value),
			"--install" => options.install = Some(PathBuf::from(value)),
			"--size" => {
				let (w, h) = value.split_once('x').ok_or("a size is WIDTHxHEIGHT")?;
				options.size = (
					w.parse().map_err(|_| "a size is WIDTHxHEIGHT")?,
					h.parse().map_err(|_| "a size is WIDTHxHEIGHT")?,
				);
			}
			"--out" => options.out = Some(PathBuf::from(value)),
			"--cache" => options.cache = Some(PathBuf::from(value)),
			"--keys" => options.keys = Some(PathBuf::from(value)),
			"--background" => options.background = Some(PathBuf::from(value)),
			"--frames" => {
				options.frames = Some(value.parse().map_err(|_| "--frames needs a number")?)
			}
			other => return Err(format!("unknown option {other}")),
		}
	}
	if options.script.as_os_str().is_empty() {
		return Err("--script FILE.jsonl is needed".to_owned());
	}
	Ok(options)
}

/// One line of the script.
struct Step {
	frame: u32,
	action: serde_json::Value,
}

fn read_script(path: &Path) -> Result<Vec<Step>, String> {
	let text = std::fs::read_to_string(path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let mut steps = Vec::new();
	for (number, line) in text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()) {
		let action: serde_json::Value =
			serde_json::from_str(line).map_err(|e| format!("line {}: {e}", number + 1))?;
		let frame =
			action["frame"].as_u64().ok_or(format!("line {}: no frame", number + 1))? as u32;
		steps.push(Step {
			frame,
			action,
		});
	}
	Ok(steps)
}

fn key_code(action: &serde_json::Value) -> Result<u16, String> {
	let name = action["key"].as_str().ok_or("a key action needs a key")?;
	u16::try_from(key_code_of_name(name))
		.ok()
		.filter(|code| *code != 0)
		.ok_or(format!("{name} is no key"))
}

/// Puts one input action into the host's devices; the actions that are not input are the caller's.
fn apply(
	host: &LuaHost,
	action: &serde_json::Value,
) -> Result<(), String> {
	let number = |name: &str| action[name].as_f64().unwrap_or(0.0);
	match action["do"].as_str().unwrap_or_default() {
		"move" => {
			host.with_input(|input| input.move_pointer(number("x") as f32, number("y") as f32))
		}
		"down" => host.with_input(|input| input.press_button(number("button") as usize)),
		"up" => host.with_input(|input| input.release_button(number("button") as usize)),
		"wheel" => host.with_input(|input| input.turn_wheel(number("notches") as i32)),
		"key_down" => {
			let code = key_code(action)?;
			host.with_input(|input| input.press_key(code));
		}
		"key_up" => {
			let code = key_code(action)?;
			host.with_input(|input| input.release_key(code));
		}
		"lua" => {
			let chunk = action["chunk"].as_str().unwrap_or_default();
			host.lua().exec(chunk, "=menu-input-chunk").map_err(|e| e.to_string())?;
		}
		"type" => {
			let text = action["text"].as_str().unwrap_or_default().to_owned();
			host.with_input(|input| text.chars().for_each(|c| input.type_character(c)));
		}
		_ => {}
	}
	Ok(())
}

fn report_row(
	host: &LuaHost,
	name: &str,
	frame: u32,
) -> Result<String, String> {
	let roots = host
		.lua()
		.eval(REPORT_CHUNK, "=menu-input-report")
		.map_err(|e| e.to_string())?
		.first()
		.and_then(Value::as_text)
		.unwrap_or_default();
	let geometry = host
		.lua()
		.eval(GEOMETRY_CHUNK, "=menu-input-geometry")
		.map_err(|e| e.to_string())?
		.first()
		.and_then(Value::as_text)
		.unwrap_or_default();
	let row = serde_json::json!({"name": name, "frame": frame, "roots": roots.split('|').collect::<Vec<_>>(), "screen": host.client().screen.get(), "geometry": geometry.split('|').collect::<Vec<_>>()});
	Ok(row.to_string())
}

/// The lines of the profile the stock's oracle starts from (`tools/oracle/ui_oracle.py`): the volumes off, the window size, the terms accepted.
const PROFILE_LINES: [&str; 12] = [
	"version=8",
	"soundVolume=0",
	"musicVolume=0",
	"ambientVolume=0",
	"vehicleEngineVolume=0",
	"jumpScareVolume=0",
	"voiceVolumePlayers=0",
	"voiceVolumeMic=0",
	"voiceEnable=false",
	"fullScreen=false",
	"showSurvivalGuide=false",
	"termsOfServiceVersion=1",
];

/// A fresh cache folder with the profile of the stock's oracle and, when asked, a key file; the options as a start reads them, written back at once.
fn prepare_cache(
	cache: &Path,
	size: (u32, u32),
	keys: Option<&Path>,
) -> Result<ClientOptionsStore, String> {
	let _ = std::fs::remove_dir_all(cache);
	std::fs::create_dir_all(cache.join("Lua")).map_err(|e| e.to_string())?;
	let profile = PROFILE_LINES.join("\n") + &format!("\nwidth={}\nheight={}\n", size.0, size.1);
	std::fs::write(cache.join("options.ini"), profile).map_err(|e| e.to_string())?;
	if let Some(keys) = keys {
		std::fs::copy(keys, cache.join("Lua").join("keysB42.ini")).map_err(|e| e.to_string())?;
	}
	let files = OptionFiles::NONE.with_client_file(cache.join("options.ini"));
	let overrides = parse_option_overrides::<&str>(&[]).map_err(|e| e.to_string())?;
	let mut store = load_options(&files, &overrides).map_err(|e| e.to_string())?.client;
	store.write_at_start().map_err(|e| e.to_string())?;
	Ok(store)
}

/// The stock's picture of the menu without the interface for a shot name, when a folder of them was given and has one.
fn background_for(
	options: &Options,
	name: &str,
) -> Option<pz_render_shared::output::Picture> {
	let path = options.background.as_ref()?.join(format!("{name}_background.png"));
	let image = pz_render_ui::decode_png(&std::fs::read(path).ok()?).ok()?;
	Some(pz_render_shared::output::Picture {
		width: image.width,
		height: image.height,
		rgba: image.pixels,
	})
}

/// The folder of the stock's pictures `--background stock` names: the newest run of the options screen that has them.
fn newest_stock_pictures() -> Result<PathBuf, String> {
	let runs = repo_root().join(".local/ui");
	let mut folders: Vec<PathBuf> = std::fs::read_dir(&runs)
		.map_err(|e| format!("cannot read {}: {e}", runs.display()))?
		.flatten()
		.map(|entry| entry.path())
		.filter(|path| {
			path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("options"))
		})
		.map(|path| path.join("shots"))
		.filter(|shots| shots.join("options_tab1_background.png").is_file())
		.collect();
	folders.sort();
	folders
		.pop()
		.ok_or_else(|| format!("no stock run of the options screen under {}", runs.display()))
}

fn run(options: &Options) -> Result<(), String> {
	let options = &Options {
		background: match &options.background {
			Some(path) if path.as_os_str() == "stock" => Some(newest_stock_pictures()?),
			other => other.clone(),
		},
		..options.clone()
	};
	let install = match &options.install {
		Some(path) => path.clone(),
		None => oracle_install()?,
	};
	let steps = read_script(&options.script)?;
	let last = steps.last().map_or(0, |step| step.frame);
	let frames = options.frames.unwrap_or(last + TAIL_FRAMES);
	let mut start = ClientStart::default();
	if let Some(cache) = &options.cache {
		start = start.with_options(prepare_cache(cache, options.size, options.keys.as_deref())?);
		start.cache_dir = Some(cache.clone());
	}
	start.resolution.new_width = options.size.0;
	start.resolution.new_height = options.size.1;
	let host = LuaHost::boot_client(&install, None, &start)?;
	let out = options.out.clone().unwrap_or_else(|| {
		let folder =
			std::env::var(ENGINE_OUT_VARIABLE).unwrap_or_else(|_| DEFAULT_ENGINE_OUT.to_owned());
		PathBuf::from(folder).join(OUT_FOLDER)
	});
	std::fs::create_dir_all(&out).map_err(|e| format!("cannot make {}: {e}", out.display()))?;
	let context = GpuContext::open(AdapterPreference::Automatic).map_err(|e| e.to_string())?;
	let mut screen = UiScreen::new(&context, options.size);
	let mut tick = 0u32;
	let mut run_frame = |screen: &mut UiScreen| -> Result<pz_render_ui::UiFrame, String> {
		tick += 1;
		let report = host.run_menu_frame(f64::from(tick) * FRAME_MS)?;
		for error in &report.event_errors {
			eprintln!("event error: {} {}", error.message, error.stack);
		}
		let frame = host.take_frame();
		screen.paint(&frame, &host.textures());
		Ok(frame)
	};
	for _ in 0..SETTLE_FRAMES {
		run_frame(&mut screen)?;
	}
	let mut rows = Vec::new();
	let mut report_rows: Vec<String> = Vec::new();
	for frame in 0..=frames {
		for step in steps.iter().filter(|step| step.frame == frame) {
			if step.action["do"] == "resize" {
				let size = (
					step.action["width"].as_u64().unwrap_or(0) as u32,
					step.action["height"].as_u64().unwrap_or(0) as u32,
				);
				host.set_display_size(size.0, size.1);
				screen = UiScreen::new(&context, size);
			}
			apply(&host, &step.action)?;
			let name = step.action["name"].as_str().unwrap_or("step");
			if step.action["do"] == "report" {
				rows.push((name.to_owned(), frame));
			}
		}
		let this_frame = run_frame(&mut screen)?;
		for step in steps.iter().filter(|step| step.frame == frame) {
			let name = step.action["name"].as_str().unwrap_or("step");
			match step.action["do"].as_str().unwrap_or_default() {
				"shot" => {
					if let Some(background) = background_for(options, name) {
						screen.paint_over(&this_frame, &host.textures(), &background);
					}
					let picture = screen.read_back().map_err(|e| e.to_string())?;
					std::fs::write(out.join(format!("{name}.png")), picture.to_png()?)
						.map_err(|e| e.to_string())?;
				}
				"report" => {}
				_ => {}
			}
		}
		for (name, at) in rows.iter().filter(|(_, at)| *at == frame) {
			let row = report_row(&host, name, *at)?;
			println!("{row}");
			report_rows.push(row);
		}
	}
	if !report_rows.is_empty() {
		std::fs::write(out.join("report.jsonl"), report_rows.join("\n") + "\n")
			.map_err(|e| e.to_string())?;
	}
	if let Some(cache) = &options.cache {
		let written =
			std::fs::read_to_string(cache.join("options.ini")).map_err(|e| e.to_string())?;
		std::fs::write(out.join("client_options.ini"), written).map_err(|e| e.to_string())?;
		std::fs::write(out.join("client.log"), host.log_lines().join("\n") + "\n")
			.map_err(|e| e.to_string())?;
		if let Ok(keys) = std::fs::read(cache.join("Lua").join("keysB42.ini")) {
			std::fs::write(out.join("keysB42.ini"), keys).map_err(|e| e.to_string())?;
		}
	}
	println!(
		"{} steps, {} frames, {} callback errors; pictures in {}",
		steps.len(),
		tick,
		host.callback_errors().len(),
		out.display()
	);
	let boot = host.report().not_yet_calls.clone();
	let later: Vec<String> = host
		.client()
		.not_yet
		.calls()
		.into_iter()
		.filter(|(name, count)| boot.get(name).is_none_or(|first| first != count))
		.map(|(name, count)| format!("{name} x{count}"))
		.collect();
	println!("names answered as not yet after the boot (or more often): {}", later.join(", "));
	for error in host.callback_errors().iter().take(5) {
		println!("callback error: {}", error);
	}
	Ok(())
}

fn main() -> ExitCode {
	match parse_options().and_then(|options| run(&options)) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("menu_input_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
