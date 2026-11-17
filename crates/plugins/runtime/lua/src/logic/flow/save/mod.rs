//! The single-player save and the Continue that reads it (spec/sim/live-start.md LS26 to LS29): the world's folder is written when a new game's build ends, when
//! the game is left, and the played character's row every ten seconds in between; Continue reads the sandbox options, the clock, the character and the floor
//! items back. The formats are the codecs of `pz-save`; the files are in [`files`].

mod character;
mod files;
mod floor;
mod items;
mod load;
mod registry;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use pz_core::CalendarDate;
use pz_entities::hecs::Entity;
use pz_lua::LuaError;
use pz_lua_classes::support::client::map_folders::map_setting_folders;
use pz_lua_classes::support::client::save_folders::world_folder;
use pz_lua_classes::support::host::Host;
use pz_lua_classes::support::sandbox_files;
use pz_lua_classes::support::world_calls::WorldCalls;
use pz_save::world::ClockRecord;

use self::character::Who;
use self::files::{WorldFacts, write_player, write_world};
use self::load::{SavedWorld, read_world};
use self::registry::ItemRegistry;
use super::context::FlowContext;

pub use self::load::SavedWorld as Saved;

/// How often the played character is written while the game runs: ten seconds of wall time (LS26).
pub const PLAYER_SAVE_INTERVAL: Duration = Duration::from_secs(10);

/// The preset the sandbox options are recorded as coming from when the screens named none.
const CUSTOM_PRESET: &str = "Custom";

/// The folder of the world the screens named; none for a host with no cache folder.
fn folder_of(cx: &FlowContext<'_>) -> Option<PathBuf> {
	let cache = cx.client.cache_dir.borrow().clone()?;
	let setup = cx.client.setup.borrow();
	world_folder(&cache, setup.game_mode_text(), setup.world_name.as_deref()?)
}

/// Writes the whole folder from the world as it is now: the first save of a new game and the save of a game that is left.
pub fn save_world(cx: &FlowContext<'_>) -> Result<(), String> {
	let (Some(api), Some(folder)) = (cx.api, folder_of(cx)) else {
		return Ok(());
	};
	let host = api.host();
	let scripts = host.world().map_err(|why| why.0)?.item_data().map_err(|why| format!("{why:?}"))?;
	let player = captured_row(cx, host, &scripts);
	let setup = cx.client.setup.borrow();
	let seed = cx.client.world_generation.borrow().seed.clone();
	let clock = clock_record(host)?;
	let options = host.options();
	let maps = resolved_maps(cx, setup.map_setting());
	let mods = active_mods(cx);
	let facts = WorldFacts {
		maps: &maps,
		seed: &seed,
		preset: setup.preset.as_deref().unwrap_or(CUSTOM_PRESET),
		sandbox: &options.sandbox,
		clock,
		mods: &mods,
		player,
	};
	let world = host.world().map_err(|why| why.0)?;
	let items = world.items();
	write_world(&folder, &facts, &scripts, &items).map_err(|why| why.0)
}

/// The ids of the mods active in the game, as the game's mod list says.
fn active_mods(cx: &FlowContext<'_>) -> Vec<String> {
	let listing = "local list = ActiveMods.getById('currentGame'):getMods() local ids = {} for i = 0, list:size() - 1 do ids[#ids + 1] = tostring(list:get(i)) end return table.concat(ids, '\\n')";
	let text = cx.lua.eval(listing, "=active-mods").ok().and_then(|values| values.into_iter().next());
	text.and_then(|value| value.as_text()).map(|ids| ids.lines().map(str::to_owned).collect()).unwrap_or_default()
}

/// The map folders the world is made of, joined with `;`: the default setting is the install's one group of maps, as the stock records it in `map_ver.bin`.
fn resolved_maps(
	cx: &FlowContext<'_>,
	setting: &str,
) -> String {
	match map_setting_folders(cx.install, setting) {
		Ok(folders) if !folders.is_empty() => folders.join(";"),
		_ => setting.to_owned(),
	}
}

/// Writes the played character's row alone (the autosave); nothing happens before a character exists.
pub fn save_player(cx: &FlowContext<'_>) -> Result<(), String> {
	let (Some(api), Some(folder)) = (cx.api, folder_of(cx)) else {
		return Ok(());
	};
	let host = api.host();
	let scripts = host.world().map_err(|why| why.0)?.item_data().map_err(|why| format!("{why:?}"))?;
	let row = captured_row(cx, host, &scripts);
	write_player(&folder, row.as_ref()).map_err(|why| why.0)
}

/// The row of the played character, or none when there is none or the world is busy.
fn captured_row(
	cx: &FlowContext<'_>,
	host: &Host,
	scripts: &pz_items::environment::ItemEnvironment,
) -> Option<pz_save::database::LocalPlayerRow> {
	let player = cx.client.local_player.get()?;
	let registry = ItemRegistry::from_scripts(scripts);
	let survivor = cx.client.survivor.borrow();
	let look = cx.client.human_look.borrow();
	character::capture(host, player, &Who { survivor: &survivor, look: &look }, &registry).ok()
}

fn clock_record(host: &Host) -> Result<ClockRecord, String> {
	let world = host.world().map_err(|why| why.0)?;
	let clock = world.clock();
	let date = clock.date();
	let hour = clock.hour_of_day() as f32;
	Ok(ClockRecord {
		nights: clock.nights_survived(),
		time_of_day: hour,
		last_time_of_day: hour,
		day: date.day,
		month: date.month,
		year: date.year,
	})
}

/// A folder the screens named that holds a living character: the one Continue loads. A folder with no row, or a dead one, runs the screens again (LS29).
pub fn saved_world(cx: &FlowContext<'_>) -> Option<SavedWorld> {
	let saved = read_world(&folder_of(cx)?);
	saved.player.is_some().then_some(saved)
}

/// The sandbox options of the folder take the place of the ones the screens made, and the Lua's table follows (LS29: the folder's file wins).
pub fn apply_sandbox(
	cx: &FlowContext<'_>,
	saved: &SavedWorld,
) {
	let (Some(api), Some(bytes)) = (cx.api, &saved.sandbox) else {
		return;
	};
	let host = api.host();
	let loaded = sandbox_files::load_save_bytes(&mut host.options_mut().sandbox, bytes);
	if loaded.is_some() {
		let _ = cx.lua.exec("getSandboxOptions():toLua()", "=continue-sandbox");
	}
}

/// The clock shows the date and the time of day the folder was saved at.
pub fn apply_clock(
	cx: &FlowContext<'_>,
	saved: &SavedWorld,
) {
	let (Some(api), Some(saved)) = (cx.api, &saved.clock) else {
		return;
	};
	if let Ok(mut world) = api.host().world_mut() {
		let mut clock = world.clock_mut();
		clock.set_time(saved.nights, f64::from(saved.time_of_day));
		clock.set_date(CalendarDate {
			year: saved.year,
			month: saved.month,
			day: saved.day,
		});
	}
}

/// The start place of the game is the place the character was saved at, so the chunks round it are the ones that get made.
pub fn apply_place(
	cx: &FlowContext<'_>,
	saved: &SavedWorld,
) {
	if let Some(row) = &saved.player {
		cx.client.setup.borrow_mut().position = [row.x.floor(), row.y.floor(), row.z];
	}
}

/// Makes the played character and the floor items of the folder in the host's world; the Lua's client state takes the character's name and look.
pub fn load_character(
	cx: &FlowContext<'_>,
	saved: &SavedWorld,
) -> Result<Option<Entity>, LuaError> {
	let (Some(api), Some(row)) = (cx.api, &saved.player) else {
		return Ok(None);
	};
	let host = api.host();
	let scripts = host
		.world()
		.map_err(|why| LuaError::host(why.0))?
		.item_data()
		.map_err(|why| LuaError::host(format!("{why:?}")))?;
	let registry = ItemRegistry::from_scripts(&scripts);
	let restored = character::restore(host, row, &registry, &scripts)
		.map_err(|why| LuaError::host(format!("the saved character was not read: {}", why.0)))?;
	cx.client.local_player.set(Some(restored.player));
	*cx.client.survivor.borrow_mut() = restored.survivor;
	*cx.client.human_look.borrow_mut() = restored.look;
	if let (Some(bytes), Ok(mut world)) = (&saved.floor_items, host.world_mut()) {
		let mut items = world.items_mut();
		let _ = floor::restore(bytes, &scripts, &mut items, &registry);
	}
	Ok(Some(restored.player))
}

/// The time of the last write of the player's row, so the autosave knows when ten seconds have passed.
#[derive(Debug)]
pub struct Autosave {
	last: Instant,
}

impl Autosave {
	pub fn start() -> Autosave {
		Autosave {
			last: Instant::now(),
		}
	}

	/// Whether the interval has passed since the last write; it starts again when it has.
	pub fn due(&mut self) -> bool {
		let due = self.last.elapsed() >= PLAYER_SAVE_INTERVAL;
		if due {
			self.last = Instant::now();
		}
		due
	}
}
