//! The zone tables of a map folder (spec map-extras.md Z1, Z11): `objects.lua` and `roomtones.lua` set the
//! global `objects`, `regions.lua` sets `regions`; each is a list of rectangle or geometry entries.

use crate::maps::lua_tables::{self, LuaHost, NoHost, Table, Value};

use super::zone::{PropertyValue, Zone, ZoneGeometry};

/// The geometry names of an entry (Z1).
const POLYGON_NAME: &str = "polygon";
const POLYLINE_NAME: &str = "polyline";
/// Z1: a polygon has at least three points, a polyline at least two.
const FEWEST_POLYGON_POINTS: usize = 3;
const FEWEST_POLYLINE_POINTS: usize = 2;

/// The entries of one zone file, and the entries that could not be read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ZoneFile {
	pub zones: Vec<Zone>,
	/// One line per unreadable entry (its position in the list and why); the entry is skipped.
	pub problems: Vec<String>,
}

/// Z1, Z11: reads the list a zone file stores in the global `list_name` (`objects` or `regions`). A file that does
/// not run, or has no such list, gives no zones and one problem.
pub fn read_zone_file(text: &str, list_name: &str) -> ZoneFile {
	read_zone_file_with(text, list_name, &mut NoHost)
}

fn read_zone_file_with(text: &str, list_name: &str, host: &mut dyn LuaHost) -> ZoneFile {
	let mut file = ZoneFile::default();
	let chunk = match lua_tables::run_chunk(text, host) {
		Ok(chunk) => chunk,
		Err(error) => {
			file.problems.push(format!("file does not run: {error}"));
			return file;
		}
	};
	let Some(Value::Table(list)) = chunk.globals.get(list_name) else {
		file.problems
			.push(format!("the file sets no list {list_name}"));
		return file;
	};
	for (position, entry) in list.items().into_iter().enumerate() {
		match zone_of_entry(entry) {
			Ok(zone) => file.zones.push(zone),
			Err(why) => file.problems.push(format!("entry {}: {why}", position + 1)),
		}
	}
	file
}

fn zone_of_entry(entry: &Value) -> Result<Zone, String> {
	let Some(table) = entry.as_table() else {
		return Err("not a table".to_owned());
	};
	let name = text_field(table, "name");
	let kind = text_field(table, "type");
	let z = whole_number(table, "z")?;
	let mut zone = match table.get("geometry") {
		None | Some(Value::Nil) => {
			let origin = (whole_number(table, "x")?, whole_number(table, "y")?, z);
			Zone::rectangle(
				&name,
				&kind,
				origin,
				(
					whole_number(table, "width")?,
					whole_number(table, "height")?,
				),
			)
		}
		Some(Value::Text(shape)) => {
			Zone::with_geometry(&name, &kind, z, geometry_of(table, shape)?)
		}
		Some(_) => return Err("geometry is not a text".to_owned()),
	};
	zone.properties = properties_of(table);
	Ok(zone)
}

fn text_field(table: &Table, key: &str) -> String {
	table
		.get(key)
		.and_then(Value::as_text)
		.unwrap_or("")
		.to_owned()
}

fn whole_number(table: &Table, key: &str) -> Result<i32, String> {
	let number = table
		.get(key)
		.and_then(Value::as_number)
		.ok_or_else(|| format!("{key} is missing or not a number"))?;
	if !number.is_finite() {
		return Err(format!("{key} is not a finite number"));
	}
	Ok(number as i32)
}

fn geometry_of(table: &Table, shape: &str) -> Result<ZoneGeometry, String> {
	let points = point_values(table)?;
	match shape {
		POLYGON_NAME if points.len() / 2 >= FEWEST_POLYGON_POINTS => {
			Ok(ZoneGeometry::Polygon { points })
		}
		POLYLINE_NAME if points.len() / 2 >= FEWEST_POLYLINE_POINTS => {
			let line_width = match table.get("lineWidth") {
				Some(Value::Number(width)) if width.is_finite() => Some(*width as i32),
				_ => None,
			};
			Ok(ZoneGeometry::Polyline { points, line_width })
		}
		POLYGON_NAME | POLYLINE_NAME => Err("too few points".to_owned()),
		other => Err(format!("unknown geometry {other}")),
	}
}

fn point_values(table: &Table) -> Result<Vec<f64>, String> {
	let Some(Value::Table(list)) = table.get("points") else {
		return Err("points are missing".to_owned());
	};
	let values: Option<Vec<f64>> = list.items().into_iter().map(Value::as_number).collect();
	match values {
		Some(values) if values.len() % 2 == 0 => Ok(values),
		Some(_) => Err("points have an odd count of numbers".to_owned()),
		None => Err("points hold something that is not a number".to_owned()),
	}
}

fn properties_of(table: &Table) -> Vec<(String, PropertyValue)> {
	let Some(Value::Table(properties)) = table.get("properties") else {
		return Vec::new();
	};
	properties
		.named()
		.filter_map(|(name, value)| {
			let value = match value {
				Value::Text(text) => PropertyValue::Text(text.clone()),
				Value::Number(number) => PropertyValue::Number(*number),
				Value::Boolean(flag) => PropertyValue::Boolean(*flag),
				_ => return None,
			};
			Some((name.to_owned(), value))
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	const SAMPLE: &str = r#"objects = {
  { name = "Shop", type = "ZombiesType", x = 10, y = 20, z = 0, width = 5, height = 6 },
  { name = "", type = "", z = 1, geometry = "polygon", points = { 0, 0, 4, 0, 4, 4 } },
  { name = "", type = "Animal", z = 0, geometry = "polyline", points = { 0, 0, 9, 0 }, lineWidth = 4,
    properties = { Direction = "N", Count = 2, Open = false } },
}"#;

	#[test]
	fn rectangles_polygons_and_polylines_are_read_with_their_properties() {
		let file = read_zone_file(SAMPLE, "objects");
		assert!(file.problems.is_empty(), "{:?}", file.problems);
		assert_eq!(file.zones.len(), 3);
		assert_eq!(file.zones[0].kind, "ZombiesType");
		assert_eq!((file.zones[0].x, file.zones[0].width), (10, 5));
		assert_eq!(file.zones[1].point_value_count(), 6);
		assert!(!file.zones[1].has_bounds(), "Z7: a polygon has no bounds");
		assert!(
			file.zones[2].has_bounds(),
			"Z7: a widened polyline has the bounds of its outline"
		);
		assert_eq!(
			file.zones[2].property("Direction"),
			Some(&PropertyValue::Text("N".into()))
		);
		assert_eq!(
			file.zones[2].property("Count"),
			Some(&PropertyValue::Number(2.0))
		);
		assert_eq!(
			file.zones[2].property("Open"),
			Some(&PropertyValue::Boolean(false))
		);
	}

	#[test]
	fn a_bad_entry_is_skipped_with_a_problem_and_the_rest_is_read() {
		let text = "objects = { 5, { name = 'a', type = 't', z = 0 }, { z = 0, geometry = 'polygon', points = {1, 2, 3} },\n\
                    { z = 0, geometry = 'ring', points = {1, 2, 3, 4} }, { name = 'ok', x = 1, y = 2, z = 0, width = 3, height = 4 } }";
		let file = read_zone_file(text, "objects");
		assert_eq!(file.zones.len(), 1);
		assert_eq!(file.problems.len(), 4);
	}

	#[test]
	fn a_file_that_does_not_run_or_sets_no_list_gives_one_problem() {
		assert_eq!(read_zone_file("objects = {", "objects").problems.len(), 1);
		assert_eq!(read_zone_file("regions = {}", "objects").problems.len(), 1);
		assert_eq!(read_zone_file("", "objects").zones.len(), 0);
	}
}
