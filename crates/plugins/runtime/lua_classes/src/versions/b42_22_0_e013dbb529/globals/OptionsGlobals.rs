//! The global functions of the options and the cache folder (interface step U5): the lists the option and load screens read (the user's sandbox presets, the
//! saved games, the mod folders), the settings folder of the server screens, the Steam answers of a client with no Steam and the `log` the Lua writes to the
//! client's log.
//!
//! spec/ui/options.md O16, spec/ui/core-and-misc-api.md N2, N8, N13, spec/data/mods-layout.md D1 to D4.

use std::path::PathBuf;
use std::rc::Rc;

use pz_lua::{MethodDef, ParamType, Return, Value};

use crate::classes::zombie::network::server_settings_manager::CLASS_NAME as SETTINGS_MANAGER_CLASS;
use crate::support::client::ClientState;
use crate::support::client::cache_listings::{mod_folders, sandbox_presets, saved_game_names};
use crate::support::client::save_info::save_info;
use crate::support::sandbox_files::preset_file;
use crate::support::client::state_class::{StateClass, object};
use crate::support::host::Host;

/// The name of the deprecated server list file a client with no Steam has (O16).
const SERVER_LIST_FILE: &str = "ServerList.txt";

pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	let class = StateClass::<ClientState>::new(host.client(), "OptionsGlobals", "OptionsGlobals")
		.static_fn("getSandboxPresets", &[], "ArrayList", |c| {
			let names = cache_of(c.state).map(|cache| sandbox_presets(&cache)).unwrap_or_default();
			Ok(c.state
				.lists
				.make("ArrayList", names.iter().map(|name| Value::text(name)).collect()))
		})
		// the preset file of the user's folder is removed; a name with no file is not an error (measured on the stock client)
		.static_fn("deleteSandboxPreset", &[ParamType::Text], "void", |c| {
			if let (Some(cache), Some(name)) = (cache_of(c.state), c.text(0)) {
				let _ = std::fs::remove_file(preset_file(&cache, name));
			}
			Ok(Return::Void)
		})
		// the saved games as `<game mode>/<world>`, below the saves folder (measured on the stock client); the other table is empty there
		.static_fn("getFullSaveDirectoryTable", &[], "KahluaTable", |c| {
			let saves = cache_of(c.state).map(|cache| saved_game_names(&cache)).unwrap_or_default();
			Ok(Return::Array(saves.into_iter().map(Return::Text).collect()))
		})
		.static_fn("getSaveDirectoryTable", &[], "KahluaTable", |_| Ok(Return::Array(Vec::new())))
		// what the load screen shows of a saved game (measured on the stock client)
		.static_fn("getSaveInfo", &[ParamType::Text], "KahluaTable", |c| {
			let Some((cache, relative)) = cache_of(c.state).zip(c.text(0).map(str::to_owned)) else {
				return Ok(Return::Null);
			};
			save_info(c, &cache, &relative)
		})
		.static_fn("getModDirectoryTable", &[], "KahluaTable", |c| {
			let mods = cache_of(c.state).map(|cache| mod_folders(&cache)).unwrap_or_default();
			Ok(path_array(&mods))
		})
		// pzr:dev D207 the saved server list (`db/ServerList.db`) is not read: the list the multiplayer screens get is empty
		.static_fn("getServerList", &[], "KahluaTable", |_| Ok(Return::Array(Vec::new())))
		// the list is kept in the file of this name when Steam is not running (spec/ui/options.md O16)
		.static_fn("getServerListFile", &[], "String", |_| {
			Ok(Return::Text(SERVER_LIST_FILE.to_owned()))
		})
		.static_fn("getServerSettingsManager", &[], "ServerSettingsManager", |_| {
			Ok(object(SETTINGS_MANAGER_CLASS, 0))
		})
		.static_fn("getFileSeparator", &[], "String", |_| Ok(Return::Text("/".to_owned())))
		// the streamer mode is the option `vehicleStreamerMode` (N2)
		.static_fn("getStreamModeActive", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.options.borrow().flag("vehicleStreamerMode")))
		})
		// no local player has a disconnect cooldown outside a server with the safety system (N3)
		.static_fn("isQuitCooldown", &[], "boolean", |_| Ok(Return::Bool(false)))
		// the wall clock in whole seconds since 1970: the name of a new world is made from it (spec/ui/boot-and-flow.md B10, measured `2026-11-07_23-17-46`)
		.static_fn("getTimestamp", &[], "long", |_| Ok(Return::Int(unix_seconds())))
		// the frame rate the interface updates ran at, at most the frame rate lock (spec/ui/boot-and-flow.md B20)
		.static_fn("getAverageFPS", &[], "int", |c| {
			let cap = i64::from(c.state.performance.frame_rate.get());
			let measured = c.state.frame_seconds.get().filter(|seconds| *seconds > 0.0);
			Ok(Return::Int(
				measured.map_or(cap, |seconds| ((1.0 / seconds).round() as i64).min(cap)),
			))
		})
		.static_fn("isSteamOverlayEnabled", &[], "boolean", |_| Ok(Return::Bool(false)))
		// no Steam user: the stock answers nil (spec/ui/core-and-misc-api.md N2)
		.static_fn("getCurrentUserSteamID", &[], "String", |_| Ok(Return::Null))
		.static_fn("log", &[ParamType::Object, ParamType::Text], "void", |c| {
			let kind = c.constant_text(0).unwrap_or_default();
			c.state.log_line(format!("{kind}: {}", c.text(1).unwrap_or_default()));
			Ok(Return::Void)
		});
	class.build().statics
}

fn cache_of(state: &ClientState) -> Option<PathBuf> {
	state.cache_dir.borrow().clone()
}

/// A Lua array of path texts.
fn path_array(paths: &[PathBuf]) -> Return {
	Return::Array(
		paths.iter().map(|path| Return::Text(path.to_string_lossy().into_owned())).collect(),
	)
}

/// The wall clock in whole seconds since 1970.
fn unix_seconds() -> i64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map_or(0, |since| since.as_secs() as i64)
}
