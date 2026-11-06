//! The server start after the Lua files have run: the server's own Lua files (the spawn regions), the spawn points of
//! the loaded maps, and the events that fire before the server reports itself started, in the order the stock
//! server fires them (spec/lua-api/boot-values.md B8). Errors are never fatal; they go in the report's log.

use std::path::Path;

use pz_lua::{Lua, LuaError, Value};

use super::BootError;
use super::report::BootReport;
use crate::host::EventRegistry;
use crate::surface::{FiredEvent, SurfaceList};

/// The maps whose spawn points a default server loads (its `Map` setting).
const DEFAULT_MAPS: [&str; 1] = ["Muldraugh, KY"];
/// The maps the default spawn region file offers.
const DEFAULT_REGION_MAPS: [&str; 4] = [
	"Muldraugh, KY",
	"West Point, KY",
	"Rosewood, KY",
	"Riverside, KY",
];
const MAPS_FOLDER: &str = "media/maps";
const SPAWN_POINTS_FILE: &str = "spawnpoints.lua";
/// Events the shipped Lua fires itself by name start with a lower-case letter; the engine fires the others.
fn fired_by_the_engine(event: &FiredEvent) -> bool {
	event.name.chars().next().is_some_and(char::is_uppercase)
}

/// What the server starts with.
#[derive(Clone, Debug)]
pub struct StartOptions {
	/// Map folders whose `spawnpoints.lua` runs.
	pub maps: Vec<String>,
	/// Map folders the spawn region file lists.
	pub region_maps: Vec<String>,
}

impl Default for StartOptions {
	fn default() -> Self {
		StartOptions {
			maps: DEFAULT_MAPS.map(String::from).to_vec(),
			region_maps: DEFAULT_REGION_MAPS.map(String::from).to_vec(),
		}
	}
}

/// The text of the spawn region file a new server writes: one region per map, each pointing at the map's spawn points.
pub fn spawn_regions_text(region_maps: &[String]) -> String {
	let mut text = String::from("function SpawnRegions()\n\treturn {\n");
	for map in region_maps {
		text += &format!(
			"\t\t{{ name = \"{map}\", file = \"{MAPS_FOLDER}/{map}/{SPAWN_POINTS_FILE}\" }},\n"
		);
	}
	text + "\t}\nend\n"
}

/// Runs the server's start after [`super::boot_dedicated_server`].
pub fn start_dedicated_server(
	lua: &Lua,
	install: &Path,
	surface: &SurfaceList,
	events: &EventRegistry,
	options: &StartOptions,
	report: &mut BootReport,
) -> Result<(), BootError> {
	run_chunk(
		lua,
		&spawn_regions_text(&options.region_maps),
		"=spawnregions",
		report,
	);
	for map in &options.maps {
		let path = install.join(MAPS_FOLDER).join(map).join(SPAWN_POINTS_FILE);
		match std::fs::read(&path) {
			Ok(bytes) => run_bytes(lua, &bytes, &format!("={map}/{SPAWN_POINTS_FILE}"), report),
			Err(error) => report
				.log
				.push(format!("WARN : cannot read {}: {error}", path.display())),
		}
	}
	for event in surface
		.start_events
		.iter()
		.filter(|e| fired_by_the_engine(e))
	{
		let args = event_arguments(lua, event)?;
		for error in events.trigger(&event.name, &args)? {
			report.log.push(format!(
				"ERROR: Lua event {}> {}",
				error.event, error.message
			));
		}
	}
	Ok(())
}

/// Stand-ins for the arguments an event carries: an empty table, a plain Java value, zero or false.
fn event_arguments(lua: &Lua, event: &FiredEvent) -> Result<Vec<Value>, LuaError> {
	event
		.arg_types
		.iter()
		.map(|ty| {
			Ok(match ty.as_str() {
				"table" => Value::Table(lua.create_table()),
				"userdata" => lua.java_value(None, "")?,
				"number" => Value::Number(0.0),
				"boolean" => Value::Bool(false),
				_ => Value::Nil,
			})
		})
		.collect()
}

fn run_chunk(lua: &Lua, source: &str, name: &str, report: &mut BootReport) {
	run_bytes(lua, source.as_bytes(), name, report);
}

fn run_bytes(lua: &Lua, source: &[u8], name: &str, report: &mut BootReport) {
	if let Err(error) = lua
		.load_file_bytes(source, name)
		.and_then(|function| function.call(&[]))
	{
		report
			.log
			.push(format!("ERROR: Lua {name}> {}", error.message()));
	}
}
