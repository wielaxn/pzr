//! The loading screen's entry and the world build it stands for (spec/ui/boot-and-flow.md B13, B14; spec/sim/live-start.md LS3, LS7): the work of the entry
//! on the main thread, then the build's steps, one in each frame, so the screen is drawn and answers input while the world is made.

use pz_lua::LuaError;
use pz_lua_classes::support::client::save_folders::{world_folder, write_latest_save};

use super::build::WorldBuild;
use super::context::FlowContext;
use super::load_events::EVENT_PRE_MAP_LOAD;
use super::loading_screen::LoadingScreen;
use crate::logic::boot::run_server_folder;
use crate::logic::host::EventError;

/// The file whose absence makes a save a new game (B13).
const MAP_VERSION_FILE: &str = "map_ver.bin";

/// The loading screen with the world build still to run.
pub struct Loading {
	pub screen: LoadingScreen,
	build: WorldBuild,
	/// What the entry and the build logged: listeners that failed.
	pub errors: Vec<EventError>,
}

/// The entry of the loading screen (B13): the server Lua runs, `latestSave.ini` is written, `OnPreMapLoad` fires and the build begins.
pub fn enter_loading(cx: &FlowContext<'_>) -> Result<Loading, LuaError> {
	if let Some(runner) = cx.runner {
		match run_server_folder(cx.lua, runner) {
			Ok(report) => cx.client.console.borrow_mut().extend(report.log),
			Err(why) => cx.client.log_line(format!("the server Lua failed to run: {why}")),
		}
	}
	let setup = cx.client.setup.borrow().clone();
	let world_name = setup.world_name.clone().unwrap_or_default();
	let game_mode = setup.game_mode_text().to_owned();
	let cache = cx.client.cache_dir.borrow().clone();
	let mut new_game = true;
	if let Some(cache) = &cache {
		// the world folder must exist; the stock exits when it does not, ours tells and goes on
		if let Err(why) = write_latest_save(cache, &world_name, &game_mode) {
			cx.client.log_line(format!("latestSave.ini was not written: {why}"));
		}
		new_game = world_folder(cache, &game_mode, &world_name)
			.is_none_or(|folder| !folder.join(MAP_VERSION_FILE).exists());
	}
	let errors = cx.fire(EVENT_PRE_MAP_LOAD, &[])?;
	Ok(Loading {
		screen: LoadingScreen::new(new_game)
			.with_debug(cx.client.debug.mode())
			.with_skipped_intro_wait(cx.client.skip_new_game_intro_wait.get()),
		build: WorldBuild::start(cx, new_game),
		errors,
	})
}

impl Loading {
	/// One frame of the build: the screen's clock moves and the next step runs; when the last one has run the world is ready (the worker thread of the
	/// stock has ended).
	pub fn step(
		&mut self,
		cx: &FlowContext<'_>,
		frame_seconds: f64,
	) -> Result<(), LuaError> {
		self.screen.update(frame_seconds);
		if self.screen.is_world_ready() {
			return Ok(());
		}
		let advanced = self.build.advance(cx, self.screen.seconds())?;
		self.errors.extend(advanced.errors);
		if advanced.finished {
			self.screen.world_is_ready();
		}
		Ok(())
	}
}
