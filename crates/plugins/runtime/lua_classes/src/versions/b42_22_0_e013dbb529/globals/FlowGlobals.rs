//! The global functions that start a game, steer the screens and answer for the game's speed: `forceChangeState`, the save folder and latest-save calls, and
//! the speed control's answers. spec/ui/boot-and-flow.md B7, B10, B11.

use std::rc::Rc;

use pz_lua::{Exception, MethodDef, ParamType, Return, Value};

use crate::support::client::ClientState;
use crate::support::client::map_folders::{map_setting_folders, spawn_regions};
use crate::support::client::save_folders::{
	create_world_folder, delete_save_folder, read_latest_save,
};
use crate::support::client::screen_kind::ScreenKind;
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::host::Host;
use crate::support::params::{INT, TEXT};

/// The game's speed when the Lua asks before any speed control exists (spec/ui/boot-and-flow.md B7, measured at the first main menu).
const NO_SPEED_CONTROL: i64 = 0;

pub fn functions(host: &Rc<Host>) -> Vec<MethodDef> {
	let class = StateClass::<ClientState>::new(host.client(), "FlowGlobals", "FlowGlobals")
		.static_fn("forceChangeState", &[ParamType::Object], "void", force_change_state)
		.static_fn("getLatestSave", &[], "KahluaTable", latest_save)
		.static_fn("createWorld", &[TEXT], "void", create_world)
		.static_fn("deleteSave", &[TEXT], "void", delete_save)
		.static_fn("createRegionFile", &[], "KahluaTable", create_region_file)
		.static_fn("getLotDirectories", &[], "ArrayList", lot_directories)
		.static_fn("isIngameState", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.flow.in_game.get()))
		})
		.static_fn("getGameSpeed", &[], "int", |c| {
			Ok(Return::Int(c.state.flow.game_speed.get().map_or(NO_SPEED_CONTROL, i64::from)))
		})
		.static_fn("setGameSpeed", &[INT], "void", |c| {
			c.state.flow.game_speed.set(Some(c.int(0) as i32));
			nothing()
		})
		.static_fn("isGamePaused", &[], "boolean", |c| Ok(Return::Bool(c.state.flow.is_paused())));
	class.build().statics
}

fn force_change_state(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let screen = c.object_raw(0).and_then(ScreenKind::from_raw);
	let screen = screen.ok_or_else(|| Exception("forceChangeState needs a screen".to_string()))?;
	c.state.flow.forced.set(Some(screen));
	nothing()
}

/// The lines of `latestSave.ini` as a Lua array; an empty table when the file is missing.
fn latest_save(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let table = c.lua().create_table();
	let cache = c.state.cache_dir.borrow().clone();
	for (index, line) in cache.iter().flat_map(|dir| read_latest_save(dir)).enumerate() {
		let key = Value::Number((index + 1) as f64);
		table.set(&key, &Value::text(&line)).map_err(|why| Exception(why.to_string()))?;
	}
	Ok(Return::Value(Value::Table(table)))
}

/// Makes the save folder of the world the Lua named and gave a game mode.
fn create_world(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let name = c.text(0).unwrap_or_default();
	let game_mode = c.state.setup.borrow().game_mode_text().to_owned();
	let cache = c.state.cache_dir.borrow().clone();
	if let Some(cache) = cache {
		create_world_folder(&cache, &game_mode, name).map_err(|why| Exception(why.to_string()))?;
	}
	nothing()
}

fn delete_save(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let cache = c.state.cache_dir.borrow().clone();
	if let Some(cache) = cache {
		delete_save_folder(&cache, c.text(0).unwrap_or_default());
	}
	nothing()
}

/// The install the client runs from; an error for a client that has none.
fn install_of(c: &Cx<'_, '_, ClientState>) -> Result<std::path::PathBuf, Exception> {
	c.state
		.install
		.borrow()
		.clone()
		.ok_or_else(|| Exception("the client has no install".to_string()))
}

/// The list of `{name, file}` records of the spawn regions of the world map setting (spec/ui/core-and-misc-api.md N11).
fn create_region_file(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let setting = c.state.setup.borrow().map_setting().to_owned();
	let regions = spawn_regions(&install_of(c)?, &setting).map_err(Exception)?;
	let list = c.lua().create_table();
	for (index, (name, file)) in regions.iter().enumerate() {
		let record = c.lua().create_table();
		let failed = |why: pz_lua::LuaError| Exception(why.to_string());
		record.set_str("name", &Value::text(name)).map_err(failed)?;
		record.set_str("file", &Value::text(file)).map_err(failed)?;
		list.set(&Value::Number((index + 1) as f64), &Value::Table(record)).map_err(failed)?;
	}
	Ok(Return::Value(Value::Table(list)))
}

/// The folders of the world map setting as a list.
fn lot_directories(c: &Cx<'_, '_, ClientState>) -> Result<Return, Exception> {
	let setting = c.state.setup.borrow().map_setting().to_owned();
	let folders = map_setting_folders(&install_of(c)?, &setting).map_err(Exception)?;
	Ok(c.state.lists.make("ArrayList", folders.iter().map(|folder| Value::text(folder)).collect()))
}
