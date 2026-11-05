//! Basement spawn locations (spec map-extras.md B5): the `Basement` zones of `objects.lua`, the table form of
//! `addSpawnLocations` and the zones other Lua registers.

use super::definitions::StairDirection;
use crate::maps::lua_tables::{Table, Value};
use crate::maps::zones::{PropertyValue, Zone};

/// B5: the zone type of a spawn location and its property names.
pub const LOCATION_ZONE_TYPE: &str = "Basement";
const STAIR_X_PROPERTY: &str = "StairX";
const STAIR_Y_PROPERTY: &str = "StairY";
const STAIR_DIRECTION_PROPERTY: &str = "StairDirection";
const ACCESS_PROPERTY: &str = "Access";
/// B5 table form: the entry keys.
const TABLE_X: &str = "x";
const TABLE_Y: &str = "y";
const TABLE_Z: &str = "z";
const TABLE_STAIR_DIRECTION: &str = "stairDir";
const TABLE_CHOICES: &str = "choices";
const TABLE_ACCESS: &str = "access";
/// B5 table form: a location is one square with no stair offset.
const TABLE_FORM_SIZE: i32 = 1;

/// A place where a basement may go: the zone it must fit inside, the square its stair reaches the level above,
/// the stair direction and, optionally, the access stamp that goes on the stair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnLocation {
	pub x: i32,
	pub y: i32,
	pub z: i32,
	pub width: i32,
	pub height: i32,
	/// The stair square in world squares (the zone's corner plus `StairX`, `StairY`).
	pub stair_x: i32,
	pub stair_y: i32,
	pub direction: StairDirection,
	pub access: Option<String>,
	/// B5, B6c: the definition names a table-form location offers, in the order written; `None` offers every
	/// definition.
	pub choices: Option<Vec<String>>,
}

/// B5 (a): the locations among some zones, in zone order. Only rectangles count.
pub fn spawn_locations(zones: &[Zone]) -> Vec<SpawnLocation> {
	zones.iter().filter_map(location_of_zone).collect()
}

fn whole(number: f64) -> Option<i32> {
	(number.is_finite() && number.abs() < 1.0e9).then_some(number as i32)
}

fn zone_number(zone: &Zone, name: &str) -> Option<i32> {
	match zone.property(name)? {
		PropertyValue::Number(n) => whole(*n),
		_ => None,
	}
}

fn location_of_zone(zone: &Zone) -> Option<SpawnLocation> {
	if zone.kind != LOCATION_ZONE_TYPE || !zone.is_rectangle() {
		return None;
	}
	let direction = match zone.property(STAIR_DIRECTION_PROPERTY) {
		Some(PropertyValue::Text(word)) => StairDirection::from_property(word),
		_ => StairDirection::North,
	};
	let access = match zone.property(ACCESS_PROPERTY) {
		Some(PropertyValue::Text(name)) => Some(name.clone()),
		_ => None,
	};
	Some(SpawnLocation {
		x: zone.x,
		y: zone.y,
		z: zone.z,
		width: zone.width,
		height: zone.height,
		stair_x: zone
			.x
			.checked_add(zone_number(zone, STAIR_X_PROPERTY).unwrap_or(0))?,
		stair_y: zone
			.y
			.checked_add(zone_number(zone, STAIR_Y_PROPERTY).unwrap_or(0))?,
		direction,
		access,
		choices: None,
	})
}

/// B5 (a), for a zone Lua registers by call: the rectangle and the properties table.
pub fn location_of_registered_zone(
	(x, y, z): (i32, i32, i32),
	(width, height): (i32, i32),
	properties: &Table,
) -> Option<SpawnLocation> {
	let number = |name: &str| {
		properties
			.get(name)
			.and_then(Value::as_number)
			.and_then(whole)
	};
	let direction = match properties
		.get(STAIR_DIRECTION_PROPERTY)
		.and_then(Value::as_text)
	{
		Some(word) => StairDirection::from_property(word),
		None => StairDirection::North,
	};
	Some(SpawnLocation {
		x,
		y,
		z,
		width,
		height,
		stair_x: x.checked_add(number(STAIR_X_PROPERTY).unwrap_or(0))?,
		stair_y: y.checked_add(number(STAIR_Y_PROPERTY).unwrap_or(0))?,
		direction,
		access: properties
			.get(ACCESS_PROPERTY)
			.and_then(Value::as_text)
			.map(str::to_owned),
		choices: None,
	})
}

/// B5 (b): one entry of the table given to `addSpawnLocations`. An entry without a usable `x` or `y` is left
/// out.
pub fn location_of_table_entry(entry: &Table) -> Option<SpawnLocation> {
	let number = |name: &str| entry.get(name).and_then(Value::as_number).and_then(whole);
	let (x, y) = (number(TABLE_X)?, number(TABLE_Y)?);
	let direction = match entry.get(TABLE_STAIR_DIRECTION).and_then(Value::as_text) {
		Some(word) => StairDirection::from_word(word),
		None => StairDirection::West,
	};
	let choices = entry
		.get(TABLE_CHOICES)
		.and_then(Value::as_table)
		.map(|list| {
			list.items()
				.into_iter()
				.filter_map(|name| name.as_text().map(str::to_owned))
				.collect()
		});
	Some(SpawnLocation {
		x,
		y,
		z: number(TABLE_Z).unwrap_or(0),
		width: TABLE_FORM_SIZE,
		height: TABLE_FORM_SIZE,
		stair_x: x,
		stair_y: y,
		direction,
		access: entry
			.get(TABLE_ACCESS)
			.and_then(Value::as_text)
			.map(str::to_owned),
		choices,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	fn zone(kind: &str, properties: Vec<(&str, PropertyValue)>) -> Zone {
		let mut zone = Zone::rectangle("", kind, (100, 200, 0), (8, 12));
		zone.properties = properties
			.into_iter()
			.map(|(k, v)| (k.to_owned(), v))
			.collect();
		zone
	}

	fn text(t: &str) -> PropertyValue {
		PropertyValue::Text(t.to_owned())
	}

	#[test]
	fn a_basement_zone_gives_its_stair_square_from_the_zones_corner() {
		let zones = [
			zone("Ranch", vec![]),
			zone(
				"Basement",
				vec![
					("StairX", PropertyValue::Number(7.0)),
					("StairY", PropertyValue::Number(2.0)),
					("StairDirection", text("S")),
					("Access", text("ba_house")),
				],
			),
			zone("Basement", vec![("StairX", PropertyValue::Number(1.0))]),
		];
		let found = spawn_locations(&zones);
		assert_eq!(
			found.len(),
			2,
			"a Basement zone without a direction is north"
		);
		assert_eq!((found[0].stair_x, found[0].stair_y), (107, 202));
		assert_eq!((found[1].stair_x, found[1].stair_y), (101, 200));
		assert_eq!(found[1].direction, StairDirection::North);
		assert_eq!(
			found[0].direction,
			StairDirection::West,
			"any word but N is west"
		);
		assert_eq!(found[0].access.as_deref(), Some("ba_house"));
	}

	#[test]
	fn missing_or_odd_stair_properties_use_the_defaults_without_a_panic() {
		let odd = zone(
			"Basement",
			vec![
				("StairX", PropertyValue::Number(f64::NAN)),
				("StairY", text("7")),
				("StairDirection", PropertyValue::Number(3.0)),
			],
		);
		let found = spawn_locations(&[odd, zone("Basement", vec![])]);
		assert_eq!(found.len(), 2);
		for location in &found {
			assert_eq!((location.stair_x, location.stair_y), (100, 200));
			assert_eq!(location.direction, StairDirection::North);
			assert_eq!(location.access, None);
		}
	}

	fn table(source: &str) -> Table {
		let host = &mut crate::maps::lua_tables::NoHost;
		let chunk =
			crate::maps::lua_tables::run_chunk(&format!("function F() return {source} end"), host)
				.unwrap();
		chunk
			.call_function("F", host)
			.unwrap()
			.as_table()
			.unwrap()
			.clone()
	}

	#[test]
	fn a_table_entry_is_one_square_with_the_written_choices_and_a_default_level() {
		let entry = table(
			r#"{ x = 11000, y = 9000, stairDir = "N", choices = { "a", "b", "a" }, access = "ba_x" }"#,
		);
		let found = location_of_table_entry(&entry).unwrap();
		assert_eq!(
			(found.x, found.y, found.z, found.width, found.height),
			(11000, 9000, 0, 1, 1)
		);
		assert_eq!((found.stair_x, found.stair_y), (11000, 9000));
		assert_eq!(found.direction, StairDirection::North);
		assert_eq!(
			found.choices,
			Some(vec!["a".into(), "b".into(), "a".into()])
		);
		assert_eq!(found.access.as_deref(), Some("ba_x"));
		let bare = location_of_table_entry(&table("{ x = 1, y = 2, z = -1 }")).unwrap();
		assert_eq!(
			(bare.z, bare.direction, bare.choices),
			(-1, StairDirection::West, None)
		);
	}

	#[test]
	fn a_table_entry_without_a_position_is_left_out() {
		assert_eq!(location_of_table_entry(&table("{ x = 1 }")), None);
		assert_eq!(
			location_of_table_entry(&table(r#"{ x = "1", y = 2 }"#)),
			None
		);
		assert_eq!(location_of_table_entry(&Table::default()), None);
	}

	#[test]
	fn a_registered_zone_reads_the_stair_properties_like_a_map_zone() {
		let properties =
			table(r#"{ StairX = 2, StairY = 3, StairDirection = "W", Access = "ba_y" }"#);
		let found = location_of_registered_zone((50, 60, -1), (6, 7), &properties).unwrap();
		assert_eq!((found.stair_x, found.stair_y, found.width), (52, 63, 6));
		assert_eq!(found.direction, StairDirection::West);
		assert_eq!(found.access.as_deref(), Some("ba_y"));
	}
}
