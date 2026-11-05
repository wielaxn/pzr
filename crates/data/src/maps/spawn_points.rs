//! Spawn points and spawn regions (spec map-extras.md S1 to S3; spec server-options.md S2, S3).
//!
//! A map folder's `spawnpoints.lua` defines `SpawnPoints()`, which returns a table keyed by profession id whose
//! values are lists of points. A server's `<name>_spawnregions.lua` defines `SpawnRegions()`, a list of regions
//! that name such files or carry points of their own. Both files are Lua; they run on the small reader of
//! [`super::lua_tables`] with the one helper the stock point files use, `mergeTable`, which joins lists.
//! Experiment E47 (default and custom region files, every region's points printed) is equal to this reading.

use super::lua_tables::{self, Chunk, Key, LuaError, LuaHost, NoHost, Table, Value};

/// The profession whose points are used when a profession has none (S2).
pub const FALLBACK_PROFESSION: &str = "unemployed";
/// S3: squares per legacy cell, for the `worldX`/`worldY` form.
const LEGACY_CELL_SQUARES: f64 = 300.0;

/// The helper functions the point files call.
struct PointFileHost;

impl LuaHost for PointFileHost {
	fn call(
		&mut self,
		name: &str,
		receiver: Option<&Value>,
		args: Vec<Value>,
	) -> Result<Value, String> {
		if name != "mergeTable" || receiver.is_some() {
			return Err(format!("function {name} needs the Lua runtime"));
		}
		join_lists(&args)
	}
}

/// `mergeTable(a, b, ...)`: a new list with the items of each list in turn (E47: the stock Muldraugh lists).
fn join_lists(lists: &[Value]) -> Result<Value, String> {
	let mut joined = Table::default();
	for list in lists {
		let Some(table) = list.as_table() else {
			return Err("mergeTable is given something that is not a list".to_owned());
		};
		for item in table.items() {
			let position = joined.entries.len() as i64 + 1;
			joined.entries.push((Key::Index(position), item.clone()));
		}
	}
	Ok(Value::Table(joined))
}

/// A point as written, and what it means as a square (S3).
#[derive(Debug, Clone, PartialEq)]
pub enum SpawnPoint {
	/// A table with the fields it was written with, in name order.
	Fields(Vec<(String, Value)>),
	/// Something that is not a table; kept in the list, skipped when a player's point is drawn.
	NotATable(Value),
}

/// S3: where a point puts a player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpawnSquare {
	Square(i32, i32, i32),
	/// `position = "center"`: a random square near the middle of the map.
	MapCenter,
}

impl SpawnPoint {
	/// S3: `posX`, `posY` and `posZ` (default 0), moved by `300 * worldX` and `300 * worldY` when `worldX` is
	/// there; `position = "center"`; anything else gives no square.
	pub fn square(&self) -> Option<SpawnSquare> {
		let SpawnPoint::Fields(fields) = self else {
			return None;
		};
		let number = |key: &str| {
			fields
				.iter()
				.find(|(name, _)| name == key)
				.and_then(|(_, value)| value.as_number())
		};
		if fields
			.iter()
			.any(|(k, v)| k == "position" && v.as_text() == Some("center"))
		{
			return Some(SpawnSquare::MapCenter);
		}
		let (pos_x, pos_y) = (number("posX")?, number("posY")?);
		let z = number("posZ").unwrap_or(0.0);
		let (offset_x, offset_y) = match number("worldX") {
			Some(world_x) => (
				world_x * LEGACY_CELL_SQUARES,
				number("worldY").unwrap_or(0.0) * LEGACY_CELL_SQUARES,
			),
			None => (0.0, 0.0),
		};
		let square = (pos_x + offset_x, pos_y + offset_y, z);
		let in_range = [square.0, square.1, square.2]
			.iter()
			.all(|v| v.is_finite() && v.abs() < 2.0e9);
		in_range.then_some(SpawnSquare::Square(
			square.0 as i32,
			square.1 as i32,
			square.2 as i32,
		))
	}
}

/// What a profession key holds: a list of points, or something else (kept, skipped later).
#[derive(Debug, Clone, PartialEq)]
pub enum ProfessionPoints {
	List(Vec<SpawnPoint>),
	NotAList(Value),
}

/// The points of a map folder or a region: profession ids with their lists.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpawnPoints {
	pub professions: Vec<(String, ProfessionPoints)>,
}

impl SpawnPoints {
	/// The points of a profession.
	pub fn list_of(&self, profession: &str) -> Option<&[SpawnPoint]> {
		self.professions
			.iter()
			.find_map(|(name, points)| match points {
				ProfessionPoints::List(list) if name == profession => Some(list.as_slice()),
				_ => None,
			})
	}

	/// S2: the points a player of a profession draws from: the profession's list, else `unemployed`'s.
	pub fn list_for_player(&self, profession: &str) -> &[SpawnPoint] {
		self.list_of(profession)
			.or_else(|| self.list_of(FALLBACK_PROFESSION))
			.unwrap_or(&[])
	}

	/// Whether any profession has a point.
	pub fn is_empty(&self) -> bool {
		self.professions.iter().all(|(_, points)| match points {
			ProfessionPoints::List(list) => list.is_empty(),
			ProfessionPoints::NotAList(_) => true,
		})
	}
}

fn points_of_table(table: &Table) -> SpawnPoints {
	let mut professions: Vec<(String, ProfessionPoints)> = table
		.named()
		.map(|(name, value)| {
			let points = match value {
				Value::Table(list) => {
					ProfessionPoints::List(list.items().into_iter().map(point_of).collect())
				}
				other => ProfessionPoints::NotAList(other.clone()),
			};
			(name.to_owned(), points)
		})
		.collect();
	professions.sort_by(|a, b| a.0.cmp(&b.0));
	SpawnPoints { professions }
}

fn point_of(value: &Value) -> SpawnPoint {
	match value {
		Value::Table(table) => {
			let mut fields: Vec<(String, Value)> = table
				.named()
				.map(|(k, v)| (k.to_owned(), v.clone()))
				.collect();
			fields.sort_by(|a, b| a.0.cmp(&b.0));
			SpawnPoint::Fields(fields)
		}
		other => SpawnPoint::NotATable(other.clone()),
	}
}

/// S1: runs `SpawnPoints()` of a point file. A file without that function, or that does not run, is an error.
pub fn read_spawn_points(text: &str) -> Result<SpawnPoints, LuaError> {
	let chunk = lua_tables::run_chunk(text, &mut PointFileHost)?;
	let value = chunk.call_function("SpawnPoints", &mut PointFileHost)?;
	match value {
		Value::Table(table) => Ok(points_of_table(&table)),
		_ => Err(LuaError("SpawnPoints() does not return a table".to_owned())),
	}
}

/// A spawn region the server offers (spec server-options.md S2).
#[derive(Debug, Clone, PartialEq)]
pub struct SpawnRegion {
	pub name: String,
	/// The install path of the point file, when the region named one.
	pub file: Option<String>,
	/// The path of the point file under the server's settings folder, when the region named one.
	pub server_file: Option<String>,
	pub points: SpawnPoints,
}

/// Where the point files of regions are read from.
pub trait PointFileSource {
	/// The text of a file under the install (`file`).
	fn install_file(&self, path: &str) -> Option<String>;
	/// The text of a file under the server's settings folder (`serverfile`).
	fn server_file(&self, name: &str) -> Option<String>;
}

/// The regions and what went wrong on the way.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SpawnRegions {
	pub regions: Vec<SpawnRegion>,
	pub problems: Vec<String>,
}

/// Server-options S2: runs `SpawnRegions()` and keeps each entry that is a table with a text `name` and a text
/// `file` (read from the install, wins), a text `serverfile` (read from the settings folder), or an inline
/// `points` table. A named file that cannot be read drops the region (logged); a region left without any point,
/// without a name, or an entry that is not a table is dropped. Duplicates stay, order is kept.
pub fn read_spawn_regions(
	text: &str,
	files: &dyn PointFileSource,
) -> Result<SpawnRegions, LuaError> {
	let chunk: Chunk = lua_tables::run_chunk(text, &mut NoHost)?;
	let list = chunk.call_function("SpawnRegions", &mut NoHost)?;
	let Value::Table(list) = list else {
		return Err(LuaError("SpawnRegions() does not return a list".to_owned()));
	};
	let mut result = SpawnRegions::default();
	for entry in list.items() {
		if let Some(region) = region_of(entry, files, &mut result.problems) {
			result.regions.push(region);
		}
	}
	Ok(result)
}

fn region_of(
	entry: &Value,
	files: &dyn PointFileSource,
	problems: &mut Vec<String>,
) -> Option<SpawnRegion> {
	let table = entry.as_table()?;
	let name = table.get("name")?.as_text()?.to_owned();
	let file = table
		.get("file")
		.and_then(Value::as_text)
		.map(str::to_owned);
	let server_file = table
		.get("serverfile")
		.and_then(Value::as_text)
		.map(str::to_owned);
	let points = if let Some(path) = &file {
		load_points(files.install_file(path), path, problems)?
	} else if let Some(path) = &server_file {
		load_points(files.server_file(path), path, problems)?
	} else {
		match table.get("points") {
			Some(Value::Table(points)) => points_of_table(points),
			_ => return None,
		}
	};
	if points.professions.is_empty() {
		return None;
	}
	Some(SpawnRegion {
		name,
		file,
		server_file,
		points,
	})
}

fn load_points(
	text: Option<String>,
	path: &str,
	problems: &mut Vec<String>,
) -> Option<SpawnPoints> {
	let Some(text) = text else {
		problems.push(format!(
			"\"{path}\" doesn't exist, spawn points may be broken"
		));
		return None;
	};
	match read_spawn_points(&text) {
		Ok(points) => Some(points),
		Err(error) => {
			problems.push(format!("\"{path}\": {error}"));
			None
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::collections::HashMap;

	struct Files(HashMap<&'static str, &'static str>);

	impl PointFileSource for Files {
		fn install_file(&self, path: &str) -> Option<String> {
			self.0.get(path).map(|t| (*t).to_owned())
		}
		fn server_file(&self, name: &str) -> Option<String> {
			self.0
				.get(format!("server/{name}").as_str())
				.map(|t| (*t).to_owned())
		}
	}

	const POINTS: &str = "function SpawnPoints()\n local a = { {posX=1,posY=2,posZ=0} }\n local b = { {posX=3,posY=4} }\n return { chef = mergeTable(a, b), unemployed = a, note = 5 }\nend";

	#[test]
	fn a_point_file_gives_lists_by_profession_with_joined_lists() {
		let points = read_spawn_points(POINTS).unwrap();
		assert_eq!(points.list_of("chef").unwrap().len(), 2);
		assert_eq!(points.list_of("unemployed").unwrap().len(), 1);
		assert!(points.list_of("note").is_none());
		assert!(
			matches!(points.professions[1].1, ProfessionPoints::NotAList(_)),
			"sorted by name: chef, note, unemployed"
		);
	}

	#[test]
	fn a_player_without_points_of_their_profession_draws_from_unemployed() {
		let points = read_spawn_points(POINTS).unwrap();
		assert_eq!(points.list_for_player("chef").len(), 2);
		assert_eq!(points.list_for_player("doctor").len(), 1);
		assert!(SpawnPoints::default().list_for_player("doctor").is_empty());
	}

	#[test]
	fn points_become_squares_in_the_three_forms() {
		let text = "function SpawnPoints() return { u = { {worldX=40,worldY=22,posX=67,posY=201}, {posX=5,posY=6,posZ=1}, {worldX=1,posX=5,posY=6}, {position='center'}, 'bad', {posX=1} } } end";
		let points = read_spawn_points(text).unwrap();
		let squares: Vec<_> = points
			.list_of("u")
			.unwrap()
			.iter()
			.map(SpawnPoint::square)
			.collect();
		assert_eq!(
			squares,
			[
				Some(SpawnSquare::Square(12067, 6801, 0)),
				Some(SpawnSquare::Square(5, 6, 1)),
				Some(SpawnSquare::Square(305, 6, 0)),
				Some(SpawnSquare::MapCenter),
				None,
				None
			]
		);
	}

	#[test]
	fn regions_follow_the_drop_rules() {
		let regions = r#"function SpawnRegions() return {
            { name = "A", file = "a.lua" },
            { name = "NoFile" },
            { file = "a.lua" },
            { name = "Missing", file = "nowhere.lua" },
            { name = "Both", file = "a.lua", serverfile = "s.lua" },
            { name = "Server", serverfile = "s.lua" },
            { name = "Inline", points = { unemployed = { { posX = 1, posY = 2 } } } },
            { name = "EmptyInline", points = {} },
            "text",
            { name = "A", file = "a.lua" },
        } end"#;
		let files = Files(HashMap::from([
			("a.lua", POINTS),
			(
				"server/s.lua",
				"function SpawnPoints() return { unemployed = { { posX = 9, posY = 9 } } } end",
			),
		]));
		let result = read_spawn_regions(regions, &files).unwrap();
		let names: Vec<_> = result.regions.iter().map(|r| r.name.as_str()).collect();
		assert_eq!(names, ["A", "Both", "Server", "Inline", "A"]);
		assert_eq!(
			result.regions[1].points.list_of("chef").unwrap().len(),
			2,
			"file wins over serverfile"
		);
		assert_eq!(result.problems.len(), 1);
		assert!(result.problems[0].contains("nowhere.lua"));
	}

	#[test]
	fn broken_files_are_errors_or_dropped_regions_and_never_panics() {
		assert!(read_spawn_points("").is_err());
		assert!(read_spawn_points("function SpawnPoints() return 5 end").is_err());
		assert!(
			read_spawn_points("function SpawnPoints() return { a = mergeTable(5) } end").is_err()
		);
		assert!(read_spawn_points("function SpawnPoints() return { a = other() } end").is_err());
		assert!(
			read_spawn_regions(
				"function SpawnRegions() return 1 end",
				&Files(HashMap::new())
			)
			.is_err()
		);
		let files = Files(HashMap::from([("bad.lua", "function SpawnPoints( oops")]));
		let result = read_spawn_regions(
			"function SpawnRegions() return { { name = 'x', file = 'bad.lua' } } end",
			&files,
		)
		.unwrap();
		assert!(result.regions.is_empty());
		assert_eq!(result.problems.len(), 1);
	}
}
