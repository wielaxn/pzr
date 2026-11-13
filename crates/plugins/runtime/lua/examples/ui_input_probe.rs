//! Writes the engine side of the harness `ui_input`.
//!
//!     cargo run -p pz-lua-api --release --example ui_input_probe -- [options]
//!
//!     --install DIR    the game install whose Lua is booted (default: `[install] oracle` of `.local/config.toml`)
//!     --list FILE      the surface list (default `.local/lua-api/surface.txt`)
//!     --probes DIR     the folder of the probe scripts (default `tests/oracle/ui/probes`)
//!     --scripts A,B    the script names to run, without the folder (default: the input and controller scripts of `INPUT_SCRIPTS`)
//!     --out DIR        where `mod_output.jsonl` goes (default `ui_input` in `$PZR_ENGINE_OUT`, else `.local/engine`)
//!     --audio          start the audio backend (the mode comes from `PZR_AUDIO`, which must be set to `nosound`, `nosound-realtime` or `off`: this program
//!                      never opens a sound device) and let the Lua play on it; the scenario's `mark` rows go into the call trace when `PZR_AUDIO_TRACE_FILE` is set
//!     --realtime       hold the frames to 60 a second by the wall clock (the audio harness: a sound lasts as long as its sample)
//!
//! Boots the client role of the Lua host to the main menu, then runs the probe scripts of the oracle on it frame by frame with the runner
//! `tests/oracle/ui/engine_runner.lua`: a script waits for frames, builds elements, reads them and writes rows. The rows are written in the format of the
//! stock client's probe mod, so `tests/oracle/ui/check_A.py` reads the folder as it reads a run of the stock. The scripts' pointer, key and wheel
//! calls (`P.mouse`, `P.click`, `P.key`, `P.wheel`) reach the host's devices through `PZR_INPUT`, which this program installs: the same input
//! events a window would give, with no window.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::rc::Rc;
use std::time::{Duration, Instant};

use pz_lua::{MethodDef, Overload, ParamType, Value};
use pz_lua_api::{ClientStart, InterfaceAudio, LuaHost};
use pz_lua_classes::support::client::SharedClient;
use pz_lua_classes::support::client::key_names::key_code_of_name;
use pz_options::SoundOptions;
use pz_probe_kit::config::{oracle_install, repo_root};

const ENGINE_OUT_VARIABLE: &str = "PZR_ENGINE_OUT";
const DEFAULT_ENGINE_OUT: &str = ".local/engine";
const OUT_FOLDER: &str = "ui_input";
const OUT_FILE: &str = "mod_output.jsonl";
const DEFAULT_PROBES: &str = "tests/oracle/ui/probes";
/// The runner of the scripts.
const RUNNER: &str = include_str!("../../../../../tests/oracle/ui/engine_runner.lua");
/// The scripts of the input steps that run at the menu (spec/ui/input.md, spec/ui/joypad.md); the ones that need a game world are not here.
const INPUT_SCRIPTS: [&str; 20] = [
	"A_input_mouse_state.lua",
	"A_input_down_dispatch.lua",
	"A_input_outside.lua",
	"A_input_results.lua",
	"A_input_double_click.lua",
	"A_input_capture.lua",
	"A_input_move.lua",
	"A_input_mouseover.lua",
	"A_input_wheel.lua",
	"A_input_extra_buttons.lua",
	"A_input_keyboard_events.lua",
	"A_input_wantkeyevents.lua",
	"A_input_keybindings.lua",
	"A_input_keynames.lua",
	"A_input_textentry.lua",
	"A_input_text_gating.lua",
	"A_input_players.lua",
	"A_joypad_api_shape.lua",
	"A_joypad_character_bindings.lua",
	"A_tree_callbacks.lua",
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
	out: Option<PathBuf>,
	audio: bool,
	realtime: bool,
}

fn parse_options() -> Result<Options, String> {
	let mut options = Options {
		install: None,
		list: None,
		probes: repo_root().join(DEFAULT_PROBES),
		scripts: INPUT_SCRIPTS.iter().map(|s| (*s).to_owned()).collect(),
		out: None,
		audio: false,
		realtime: false,
	};
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		match flag.as_str() {
			"--audio" => {
				options.audio = true;
				continue;
			}
			"--realtime" => {
				options.realtime = true;
				continue;
			}
			_ => {}
		}
		let value = args.next().ok_or(format!("{flag} needs a value"))?;
		match flag.as_str() {
			"--install" => options.install = Some(PathBuf::from(value)),
			"--list" => options.list = Some(PathBuf::from(value)),
			"--probes" => options.probes = PathBuf::from(value),
			"--scripts" => options.scripts = value.split(',').map(str::to_owned).collect(),
			"--out" => options.out = Some(PathBuf::from(value)),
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

/// The key names the scripts use (the names of the stock's input injector), as the code of the key and the character it types.
fn key_of(name: &str) -> Option<(u16, Option<char>)> {
	let named: [(&str, &str, Option<char>); 21] = [
		("BackSpace", "BACK", None),
		("backspace", "BACK", None),
		("Return", "RETURN", None),
		("enter", "RETURN", None),
		("Tab", "TAB", None),
		("tab", "TAB", None),
		("Escape", "ESCAPE", None),
		("esc", "ESCAPE", None),
		("Left", "LEFT", None),
		("left", "LEFT", None),
		("Right", "RIGHT", None),
		("right", "RIGHT", None),
		("minus", "MINUS", Some('-')),
		("period", "PERIOD", Some('.')),
		("shift", "LSHIFT", None),
		("Shift_L", "LSHIFT", None),
		("Control_L", "LCONTROL", None),
		("ctrl", "LCONTROL", None),
		("Alt_L", "LMENU", None),
		("alt", "LMENU", None),
		("space", "SPACE", Some(' ')),
	];
	if let Some((_, stock, typed)) = named.iter().find(|(own, _, _)| *own == name) {
		return Some((u16::try_from(key_code_of_name(stock)).ok()?, *typed));
	}
	let mut letters = name.chars();
	let (first, rest) = (letters.next()?, letters.next());
	if rest.is_some() || !first.is_ascii_alphanumeric() {
		return None;
	}
	let code = u16::try_from(key_code_of_name(&first.to_ascii_uppercase().to_string())).ok()?;
	Some((code, Some(first)))
}

/// The button of the engine an injector button number stands for: 1 left, 2 middle, 3 right.
fn button_of(number: &str) -> usize {
	match number {
		"3" => 1,
		"2" => 2,
		_ => 0,
	}
}

/// What one injected action does to the host's devices.
fn inject(
	client: &SharedClient,
	action: &str,
	argument: &str,
) {
	let (width, height) = client.screen.get();
	let mut host = client.input.host.borrow_mut();
	let control_down = [29, 157].iter().any(|&code| host.is_key_down(code));
	match action {
		"move" => {
			let at: Vec<f32> = argument.split(',').filter_map(|n| n.parse().ok()).collect();
			if let [x, y] = at[..] {
				// The host's pointer stays inside the window; the row the interface reads is one above the host's (spec/ui/input.md I2).
				host.move_pointer(
					x.clamp(0.0, width as f32 - 1.0),
					y.clamp(0.0, height as f32 - 1.0) - 1.0,
				);
			}
		}
		"mousedown" => host.press_button(button_of(argument)),
		"mouseup" => host.release_button(button_of(argument)),
		"wheel" => host.turn_wheel(argument.parse().unwrap_or(0)),
		"down" => {
			let Some((code, typed)) = key_of(argument) else {
				return;
			};
			host.press_key(code);
			if let (Some(character), false) = (typed, control_down) {
				host.type_character(character);
			}
		}
		"up" => {
			if let Some((code, _)) = key_of(argument) {
				host.release_key(code);
			}
		}
		_ => {}
	}
}

/// Installs `PZR_INPUT(action, argument)`, which the runner's `P.key`, `P.click` and the rest call.
fn install_injector(host: &LuaHost) -> Result<(), String> {
	let client = host.client().clone();
	let method = MethodDef::single(
		"PZR_INPUT",
		Overload::new(&[ParamType::Text, ParamType::Text], "void", move |call| {
			inject(&client, call.text(0).unwrap_or_default(), call.text(1).unwrap_or_default());
			Ok(pz_lua::Return::Void)
		}),
	);
	host.lua().register_global_function(method).map_err(|e| e.to_string())
}

/// The timeline markers the music event passed, with the seconds since the run began.
type SeenMarkers = Rc<RefCell<Vec<(f64, pz_audio::MusicMarker)>>>;

/// The audio of the run, shared between the frame loop and the `PZR_MARK` function the runner calls.
type SharedAudio = Rc<RefCell<Option<InterfaceAudio>>>;

/// Installs `PZR_MARK(name, frame)`, which the runner calls for every `mark` row: the step goes into the audio call trace, in order with the calls.
fn install_mark_hook(
	host: &LuaHost,
	audio: &SharedAudio,
) -> Result<(), String> {
	let audio = audio.clone();
	let method = MethodDef::single(
		"PZR_MARK",
		Overload::new(&[ParamType::Text, ParamType::Int], "void", move |call| {
			if let Some(audio) = audio.borrow_mut().as_mut() {
				audio.trace_mark(call.text(0).unwrap_or_default(), call.int(1).max(0) as u64);
			}
			Ok(pz_lua::Return::Void)
		}),
	);
	host.lua().register_global_function(method).map_err(|e| e.to_string())
}

/// Starts the audio of the run, only in a mode that opens no sound device: `PZR_AUDIO` must name one of them, so a probe cannot reach the speakers by accident.
fn start_audio(
	host: &LuaHost,
	install: &Path,
) -> Result<InterfaceAudio, String> {
	let mode = std::env::var("PZR_AUDIO").unwrap_or_default();
	if !["nosound", "nosound-realtime", "off"].contains(&mode.as_str()) {
		return Err(format!(
			"--audio needs PZR_AUDIO set to nosound, nosound-realtime or off (it is \"{mode}\"): this program never opens a sound device"
		));
	}
	let sound_options = SoundOptions::from_options(ClientStart::default().options.options());
	let audio = InterfaceAudio::start(None, &[], install, &sound_options)?;
	host.use_sound(audio.lua_backend(), audio.sound_table());
	Ok(audio)
}

/// One frame of the host and the audio's step after it; with `--realtime` the frame ends at its place on the wall clock.
fn step(
	host: &LuaHost,
	audio: &SharedAudio,
	markers: &SeenMarkers,
	frame: u32,
	pace: Option<(Instant, u32)>,
) -> Result<(), String> {
	let report = host.run_menu_frame(f64::from(frame) * FRAME_MS)?;
	for error in &report.event_errors {
		eprintln!("event error: {} {}", error.message, error.stack);
	}
	if let Some(audio) = audio.borrow_mut().as_mut() {
		audio.frame();
	}
	if let Some(sound) = host.sound() {
		let seconds = f64::from(frame) * FRAME_MS / 1000.0;
		markers
			.borrow_mut()
			.extend(sound.take_music_markers().into_iter().map(|marker| (seconds, marker)));
	}
	if let Some((started, first_frame)) = pace {
		let due = started
			+ Duration::from_secs_f64(f64::from(frame - first_frame + 1) * FRAME_MS / 1000.0);
		std::thread::sleep(due.saturating_duration_since(Instant::now()));
	}
	Ok(())
}

fn is_done(host: &LuaHost) -> bool {
	host.lua().globals().get_str("PZR_DONE").ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

/// The rows the runner wrote.
fn output_of(host: &LuaHost) -> Result<String, String> {
	let rows =
		host.lua().eval("return PZR_OUTPUT()", "=ui-input-output").map_err(|e| e.to_string())?;
	rows.first().and_then(Value::as_text).ok_or_else(|| "the runner gave no output".to_owned())
}

fn run(options: &Options) -> Result<(), String> {
	let install = match &options.install {
		Some(path) => path.clone(),
		None => oracle_install()?,
	};
	let host = LuaHost::boot_client(&install, options.list.as_deref(), &ClientStart::default())?;
	let audio: SharedAudio = Rc::new(RefCell::new(None));
	if options.audio {
		*audio.borrow_mut() = Some(start_audio(&host, &install)?);
	}
	install_mark_hook(&host, &audio)?;
	let markers: SeenMarkers = Rc::new(RefCell::new(Vec::new()));
	let pace_from = options.realtime.then(Instant::now);
	let pace = |first_frame: u32| pace_from.map(|started| (started, first_frame));
	let mut frame = 0u32;
	for _ in 0..SETTLE_FRAMES {
		frame += 1;
		step(&host, &audio, &markers, frame, pace(1))?;
	}
	install_injector(&host)?;
	hand_over_scripts(&host, options)?;
	host.lua().exec(RUNNER, "=ui-input-runner").map_err(|e| e.to_string())?;
	while !is_done(&host) && frame < MAX_FRAMES {
		frame += 1;
		step(&host, &audio, &markers, frame, pace(1))?;
	}
	// the audio is shut down before the rows are written, so the trace ends with its last line
	drop(audio.borrow_mut().take());
	let out = options.out.clone().unwrap_or_else(default_out);
	std::fs::create_dir_all(&out).map_err(|e| format!("cannot make {}: {e}", out.display()))?;
	let marker_rows: String = markers
		.borrow()
		.iter()
		.map(|(seconds, marker)| {
			format!(
				"{{\"run_s\":{seconds:.2},\"marker\":\"{}\",\"position_ms\":{}}}\n",
				marker.name, marker.position_ms
			)
		})
		.collect();
	std::fs::write(out.join("markers.jsonl"), marker_rows).map_err(|e| e.to_string())?;
	let rows = output_of(&host)?;
	std::fs::write(out.join(OUT_FILE), format!("{rows}\n")).map_err(|e| e.to_string())?;
	println!(
		"{} scripts, {} frames, {} callback errors; wrote {}",
		options.scripts.len(),
		frame,
		host.callback_errors().len(),
		out.join(OUT_FILE).display()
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
			eprintln!("ui_input_probe: {message}");
			ExitCode::FAILURE
		}
	}
}
