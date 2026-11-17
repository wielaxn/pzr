//! The members of `Core` that reach the options file and the display (spec/ui/options.md O4, O5, O10, O11): `saveOptions`, `loadOptions`, the
//! window size and mode calls and the list of video modes.

use pz_lua::{Exception, Return, Value};

use super::option_members::change_option;
use super::state_class::{Cx, StateClass, nothing};
use super::{ClientState, user_files};
use crate::support::host::fail;
use crate::support::params::{BOOLEAN, INT, TEXT};

type Context<'a, 'b> = Cx<'a, 'b, ClientState>;

/// The event of a changed window size: old width and height, then new width and height (spec/ui/events.md).
const EVENT_RESOLUTION_CHANGE: &str = "OnResolutionChange";
/// The file that keeps the list of video modes after the first call (O11), in the user's Lua folder.
const SCREEN_MODES_FILE: &str = "screenresolution.ini";
/// The separator of a resolution text (`1280x720`, O10) and the one of a mode in the list (`1280 x 720`, O11).
const RESOLUTION_SEPARATOR: char = 'x';
/// The line end of the mode file (O11).
const MODE_FILE_LINE_END: &str = "\r\n";

/// Adds the file and display members to `Core`.
pub fn with_option_file_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("saveOptions", &[], "void", |c| {
			save_options(c.state);
			nothing()
		})
		.method("loadOptions", &[], "boolean", |c| Ok(Return::Bool(load_options(c.state))))
		.method("getScreenModes", &[], "KahluaTable", |c| {
			Ok(Return::Array(screen_modes(c.state).into_iter().map(Return::Text).collect()))
		})
		.method("supportRes", &[INT, INT], "boolean", |c| {
			let size = (c.int(0) as u32, c.int(1) as u32);
			Ok(Return::Bool(c.state.display_modes.borrow().contains(&size)))
		})
		.method("setResolution", &[TEXT], "void", |c| {
			let Some(size) = parse_resolution(c.text(0).unwrap_or_default()) else {
				return Err(fail("a resolution is WIDTHxHEIGHT"));
			};
			let full_screen = c.state.options.borrow().flag("fullScreen");
			change_resolution(c, size, full_screen)?;
			save_options(c.state);
			nothing()
		})
		.method("setResolutionAndFullScreen", &[INT, INT, BOOLEAN], "void", |c| {
			change_resolution(c, (c.int(0) as u32, c.int(1) as u32), c.bool(2))?;
			nothing()
		})
		.method("setWindowed", &[BOOLEAN], "void", |c| {
			change_option(c, "fullScreen", &(!c.bool(0)).to_string())?;
			let (width, height) = c.state.screen.get();
			c.state.window_request.set(Some((width, height, !c.bool(0))));
			save_options(c.state);
			nothing()
		})
}

/// `saveOptions` (O5): the live settings are copied into the options, then the file is written, every option with its value, in the stock's order.
/// A write that fails is logged.
pub fn save_options(state: &ClientState) {
	copy_live_settings(state);
	if let Err(why) = state.options.borrow_mut().save() {
		state.log_line(format!("ERROR: the options file was not written: {why}"));
	}
}

/// The values of the performance settings and the window that the file takes from the live state (O5).
fn copy_live_settings(state: &ClientState) {
	let performance = &state.performance;
	let (width, height) = state.screen.get();
	let live = [
		("frameRate", performance.frame_rate.get().to_string()),
		("uncappedFPS", performance.uncapped.get().to_string()),
		("fogQuality", performance.fog_quality.get().to_string()),
		("viewConeOpacity", performance.view_cone_opacity.get().to_string()),
		("puddles", performance.puddles_quality.get().to_string()),
		("water", performance.water_quality.get().to_string()),
		("lightFPS", performance.lighting_fps.get().to_string()),
		("width", width.to_string()),
		("height", height.to_string()),
	];
	for (name, text) in live {
		if let Err(line) = state.options.borrow_mut().change(name, &text) {
			state.log_line(line);
		}
	}
}

/// `loadOptions`: reads the file again. False when there is no file or the options could not be read.
fn load_options(state: &ClientState) -> bool {
	let Some(path) = state.options.borrow().path().map(std::path::Path::to_path_buf) else {
		return false;
	};
	let text = std::fs::read_to_string(&path).ok();
	let read = pz_options::ClientOptionsStore::from_file_text(Some(path), text.as_deref());
	match read {
		Ok(store) if store.read_from_file() => {
			let revision = state.options.borrow().revision();
			let mut fresh = super::options_state::OptionsState::over(store);
			fresh.continue_after(revision);
			state.options.replace(fresh);
			state.apply_options_to_settings();
			true
		}
		_ => false,
	}
}

/// The size a resolution text names: `1280x720`, each part trimmed (O10).
fn parse_resolution(text: &str) -> Option<(u32, u32)> {
	let (width, height) = text.split_once(RESOLUTION_SEPARATOR)?;
	Some((width.trim().parse().ok()?, height.trim().parse().ok()?))
}

/// Changes the window size and mode: the new size is the screen's, the window is asked to follow, a change of size fires `OnResolutionChange`
/// once and is logged (O10).
fn change_resolution(
	c: &Context<'_, '_>,
	size: (u32, u32),
	full_screen: bool,
) -> Result<(), Exception> {
	let old = c.state.screen.get();
	change_option(c, "fullScreen", &full_screen.to_string())?;
	// pzr:dev D209 the window is not resized by the call: the request is left for the program that owns the window
	c.state.window_request.set(Some((size.0, size.1, full_screen)));
	if size == old {
		return Ok(());
	}
	c.state.screen.set(size);
	c.state.log_line(format!(
		"Screen resolution changed from {}x{} to {}x{} fullScreen={full_screen}",
		old.0, old.1, size.0, size.1
	));
	fire_resolution_change(c, old, size);
	Ok(())
}

fn fire_resolution_change(
	c: &Context<'_, '_>,
	old: (u32, u32),
	new: (u32, u32),
) {
	if let Ok(Value::Function(trigger)) = c.lua().globals().get_str("triggerEvent") {
		let number = |value: u32| Value::Number(f64::from(value));
		let arguments = [
			Value::text(EVENT_RESOLUTION_CHANGE),
			number(old.0),
			number(old.1),
			number(new.0),
			number(new.1),
		];
		// an error in a listener is the event registry's to report
		let _ = trigger.call(&arguments);
	}
}

/// The list of video modes as the options screen shows it (O11): the first call writes the file that keeps it, every later call reads the file.
/// A client with no cache folder keeps the list in memory.
fn screen_modes(state: &ClientState) -> Vec<String> {
	if let Some(lines) = read_mode_file(state).filter(|lines| names_only_listed_sizes(state, lines))
	{
		return lines;
	}
	let modes: Vec<String> = state
		.display_modes
		.borrow()
		.iter()
		.map(|(width, height)| format!("{width} {RESOLUTION_SEPARATOR} {height}"))
		.collect();
	write_mode_file(state, &modes);
	modes
}

// pzr:dev D941 the kept list of video modes is made again when it names a size the display does not list; the stock keeps its first list for good
/// Whether every line of the kept list names a size the display lists now (a list of a display that is gone, or of the headless list, is stale).
fn names_only_listed_sizes(
	state: &ClientState,
	lines: &[String],
) -> bool {
	let listed = state.display_modes.borrow();
	listed.is_empty()
		|| lines.iter().all(|line| {
			parse_resolution(line).is_some_and(|size| listed.contains(&size))
		})
}

fn read_mode_file(state: &ClientState) -> Option<Vec<String>> {
	let mut reader = user_files::open_reader(state, SCREEN_MODES_FILE, false)?;
	let mut lines = Vec::new();
	while let Some(line) = reader.next_line() {
		let line = line.trim();
		if !line.is_empty() {
			lines.push(line.to_owned());
		}
	}
	Some(lines)
}

fn write_mode_file(
	state: &ClientState,
	modes: &[String],
) {
	let Some(mut writer) = user_files::open_writer(state, SCREEN_MODES_FILE, true, false) else {
		return;
	};
	for mode in modes {
		writer.write(&format!("{mode} {MODE_FILE_LINE_END}"));
	}
	writer.close();
}
