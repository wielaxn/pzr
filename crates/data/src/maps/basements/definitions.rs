//! `basements.lua` (spec map-extras.md B4): the basement definitions, the access definitions and the spawn
//! location tables a map registers with its map id.

use super::locations::{SpawnLocation, location_of_registered_zone, location_of_table_entry};
use crate::maps::lua_tables::{self, LuaError, LuaHost, Table, Value};

/// The handle `Basements.getAPIv1()` gives.
const API_HANDLE: &str = "basements-api";
/// B4: the stair direction written as north; any other value is west.
const NORTH_WORD: &str = "N";
/// B5: the call that registers a `Basement` zone: map id, name, type, x, y, z, width, height, properties.
const REGISTER_ZONE_CALL: &str = "registerBasementSpawnLocation";
const REGISTER_ZONE_ARGUMENTS: usize = 9;

/// B4: which way a basement's stair goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StairDirection {
	North,
	West,
}

impl StairDirection {
	/// B4: `N` is north, anything else is west.
	pub fn from_word(word: &str) -> StairDirection {
		if word == NORTH_WORD {
			StairDirection::North
		} else {
			StairDirection::West
		}
	}

	/// B5: the zone property word (`N`, `W`, ...) read the same way.
	pub fn from_property(word: &str) -> StairDirection {
		StairDirection::from_word(word)
	}
}

/// A basement or access definition: the stamp file stem and where its stair is from the stamp's corner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BasementDefinition {
	pub name: String,
	/// Written size; not used (B4: a stamp's size is its building's bounds).
	pub width: i32,
	pub height: i32,
	pub stair_x: i32,
	pub stair_y: i32,
	pub stair_direction: StairDirection,
}

/// What `basements.lua` registered for one map id, in registration order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DefinitionSet {
	pub map_id: String,
	pub basements: Vec<BasementDefinition>,
	pub access: Vec<BasementDefinition>,
	/// The spawn location tables as written.
	pub spawn_location_tables: Vec<Table>,
	/// B5: the locations registered by `addSpawnLocations` (table form) and `registerBasementSpawnLocation` (zone
	/// form), in the order of the calls.
	pub spawn_locations: Vec<SpawnLocation>,
}

/// The registrations of a file, and the entries that could not be read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Registrations {
	pub sets: Vec<DefinitionSet>,
	pub problems: Vec<String>,
}

impl Registrations {
	fn set_for(&mut self, map_id: &str) -> &mut DefinitionSet {
		if let Some(position) = self.sets.iter().position(|s| s.map_id == map_id) {
			return &mut self.sets[position];
		}
		self.sets.push(DefinitionSet {
			map_id: map_id.to_owned(),
			..DefinitionSet::default()
		});
		self.sets.last_mut().expect("a set was just pushed")
	}

	/// B5 (b): the entries of an `addSpawnLocations` table, in order; an entry without a position is a problem.
	fn add_location_table(&mut self, map_id: &str, table: &Table) {
		let mut found = Vec::new();
		for (number, entry) in table.items().into_iter().enumerate() {
			match entry.as_table().and_then(location_of_table_entry) {
				Some(location) => found.push(location),
				None => self
					.problems
					.push(format!("spawn location {}: no usable x and y", number + 1)),
			}
		}
		let set = self.set_for(map_id);
		set.spawn_location_tables.push(table.clone());
		set.spawn_locations.extend(found);
	}

	/// B5 (a): a `Basement` zone registered by call; other zone types are not locations.
	fn add_registered_zone(&mut self, args: &[Value]) {
		let [
			Value::Text(map_id),
			_name,
			Value::Text(kind),
			x,
			y,
			z,
			width,
			height,
			Value::Table(properties),
		] = args
		else {
			self.problems.push(format!(
				"{REGISTER_ZONE_CALL} takes {REGISTER_ZONE_ARGUMENTS} arguments"
			));
			return;
		};
		if kind != super::locations::LOCATION_ZONE_TYPE {
			return;
		}
		let number = |value: &Value| {
			value
				.as_number()
				.filter(|n| n.is_finite())
				.map(|n| n as i32)
		};
		let numbers = [x, y, z, width, height].map(number);
		let [Some(x), Some(y), Some(z), Some(width), Some(height)] = numbers else {
			self.problems.push(format!(
				"{REGISTER_ZONE_CALL}: position and size must be numbers"
			));
			return;
		};
		if let Some(location) = location_of_registered_zone((x, y, z), (width, height), properties)
		{
			self.set_for(map_id).spawn_locations.push(location);
		}
	}

	fn add_definitions(&mut self, map_id: &str, table: &Table, into_access: bool) {
		let mut problems = Vec::new();
		let mut definitions = Vec::new();
		for (name, value) in table.named() {
			match definition_of(name, value) {
				Ok(definition) => definitions.push(definition),
				Err(why) => problems.push(format!("{name}: {why}")),
			}
		}
		let set = self.set_for(map_id);
		if into_access {
			set.access.extend(definitions);
		} else {
			set.basements.extend(definitions);
		}
		self.problems.extend(problems);
	}
}

fn definition_of(name: &str, value: &Value) -> Result<BasementDefinition, String> {
	let table = value.as_table().ok_or("not a table")?;
	let number = |key: &str| {
		table
			.get(key)
			.and_then(Value::as_number)
			.filter(|n| n.is_finite())
			.map(|n| n as i32)
	};
	let direction = table.get("stairDir").and_then(Value::as_text).unwrap_or("");
	Ok(BasementDefinition {
		name: name.to_owned(),
		width: number("width").unwrap_or(0),
		height: number("height").unwrap_or(0),
		stair_x: number("stairx").ok_or("stairx is missing")?,
		stair_y: number("stairy").ok_or("stairy is missing")?,
		stair_direction: StairDirection::from_word(direction),
	})
}

/// Collects what the file registers through `Basements.getAPIv1()`.
struct RegistrationHost {
	registrations: Registrations,
}

impl LuaHost for RegistrationHost {
	fn call(
		&mut self,
		name: &str,
		receiver: Option<&Value>,
		args: Vec<Value>,
	) -> Result<Value, String> {
		match (name, receiver) {
			("Basements.getAPIv1", None) => Ok(Value::Handle(API_HANDLE.to_owned())),
			(
				"addAccessDefinitions" | "addBasementDefinitions" | "addSpawnLocations",
				Some(Value::Handle(_)),
			) => {
				let (Some(Value::Text(map_id)), Some(Value::Table(table))) =
					(args.first(), args.get(1))
				else {
					return Err(format!("{name} takes a map id and a table"));
				};
				match name {
					"addAccessDefinitions" => {
						self.registrations.add_definitions(map_id, table, true)
					}
					"addBasementDefinitions" => {
						self.registrations.add_definitions(map_id, table, false)
					}
					_ => self.registrations.add_location_table(map_id, table),
				}
				Ok(Value::Nil)
			}
			(REGISTER_ZONE_CALL, Some(Value::Handle(_))) => {
				self.registrations.add_registered_zone(&args);
				Ok(Value::Nil)
			}
			_ => Err(format!("function {name} needs the Lua runtime")),
		}
	}
}

/// B4: runs `basements.lua` and collects its three registrations. A file that does not run is an error.
pub fn read_definitions(text: &str) -> Result<Registrations, LuaError> {
	let mut host = RegistrationHost {
		registrations: Registrations::default(),
	};
	lua_tables::run_chunk(text, &mut host)?;
	Ok(host.registrations)
}

#[cfg(test)]
mod tests {
	use super::*;

	const SAMPLE: &str = r#"
local basements = {
  --  old = { width=20, height=20, stairx=3, stairy=9, stairDir="N" },
  a_cellar = { width=5, height=6, stairx=1, stairy=2, stairDir="N" },
  b_cellar = { width=4, height=4, stairx=0, stairy=-1, stairDir="W" },
  c_cellar = { width=4, height=4, stairx=0, stairy=-1, stairDir="East" },
  broken = { width=4 },
}
local access = { ba_house = { width=2, height=1, stairx=0, stairy=0, stairDir="N" } }
local locations = {}
local api = Basements.getAPIv1()
api:addAccessDefinitions('Test, KY', access)
api:addBasementDefinitions('Test, KY', basements)
api:addSpawnLocations('Test, KY', locations)
"#;

	#[test]
	fn a_file_registers_three_tables_under_its_map_id() {
		let result = read_definitions(SAMPLE).unwrap();
		assert_eq!(result.sets.len(), 1);
		let set = &result.sets[0];
		assert_eq!(set.map_id, "Test, KY");
		let names: Vec<_> = set.basements.iter().map(|d| d.name.as_str()).collect();
		assert_eq!(names, ["a_cellar", "b_cellar", "c_cellar"]);
		assert_eq!(set.access.len(), 1);
		assert_eq!(set.spawn_location_tables.len(), 1);
		assert_eq!(result.problems.len(), 1);
	}

	#[test]
	fn only_n_is_north_and_any_other_word_is_west() {
		let set = &read_definitions(SAMPLE).unwrap().sets[0];
		let directions: Vec<_> = set.basements.iter().map(|d| d.stair_direction).collect();
		assert_eq!(
			directions,
			[
				StairDirection::North,
				StairDirection::West,
				StairDirection::West
			]
		);
		assert_eq!(set.basements[1].stair_y, -1);
	}

	#[test]
	fn unknown_calls_and_broken_files_are_errors() {
		assert!(read_definitions("other.thing()").is_err());
		assert!(
			read_definitions("local api = Basements.getAPIv1() api:addAccessDefinitions(5, {})")
				.is_err()
		);
		assert!(read_definitions("local api = Basements.getAPIv1() api:remove('a', {})").is_err());
		assert!(read_definitions("local x = {").is_err());
		assert_eq!(read_definitions("").unwrap(), Registrations::default());
	}

	#[test]
	fn spawn_locations_are_kept_in_the_order_of_the_calls_in_both_forms() {
		let text = r#"
local api = Basements.getAPIv1()
api:addSpawnLocations('Test, KY', {{x=10, y=20, stairDir="N", choices={"a"}}, {y=3}})
api:registerBasementSpawnLocation('Test, KY', 'e52', 'Basement', 100, 200, 0, 6, 6, {StairX=2, StairY=3, StairDirection="N"})
api:registerBasementSpawnLocation('Test, KY', 'e52', 'Other', 1, 2, 0, 6, 6, {})
api:addSpawnLocations('Test, KY', {{x=30, y=40, z=-1}})
"#;
		let result = read_definitions(text).unwrap();
		let locations = &result.sets[0].spawn_locations;
		let corners: Vec<(i32, i32)> = locations.iter().map(|l| (l.x, l.y)).collect();
		assert_eq!(corners, [(10, 20), (100, 200), (30, 40)]);
		assert_eq!(locations[1].width, 6);
		assert_eq!(locations[2].direction, StairDirection::West);
		assert_eq!(result.problems.len(), 1, "the entry without x is reported");
	}

	#[test]
	fn a_zone_call_with_odd_arguments_is_a_problem_not_a_panic() {
		let text = r#"
local api = Basements.getAPIv1()
api:registerBasementSpawnLocation('Test, KY', 'e52', 'Basement', 'x', 2, 0, 6, 6, {})
api:registerBasementSpawnLocation('Test, KY')
"#;
		let result = read_definitions(text).unwrap();
		assert!(result.sets.is_empty() || result.sets[0].spawn_locations.is_empty());
		assert_eq!(result.problems.len(), 2);
	}
}
