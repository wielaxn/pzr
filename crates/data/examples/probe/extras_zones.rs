//! Probe lines for the zone tables, the street file and the plain zone list (harness `map_extras`; spec
//! `spec/data/map-extras.md` Z1 to Z11, N1, N2).

use std::collections::BTreeMap;
use std::path::Path;

use pz_data::maps::MapFolder;
use pz_data::maps::zones::{
	LotBounds, Street, Zone, ZoneGeometry, ZoneIndex, nav_zones, plain_zone_list, read_streets,
	read_zone_file,
};
use pz_probe_kit::json;

/// The squares E23 looked at with `getZones`.
const LOOKUP_SQUARES: [(i32, i32, i32); 4] = [
	(12120, 1250, 0),
	(10600, 9400, 0),
	(11000, 9700, 0),
	(8000, 11500, 0),
];

/// Lines for one map folder at `folder_path`.
pub fn lines(folder_name: &str, folder_path: &Path) -> Result<Vec<String>, String> {
	let read = |file: &str| {
		std::fs::read(folder_path.join(file))
			.ok()
			.map(|b| String::from_utf8_lossy(&b).into_owned())
	};
	let mut out = Vec::new();
	let objects = zone_file(read("objects.lua"), "objects", &mut out);
	let regions = zone_file(read("regions.lua"), "regions", &mut out);
	let room_tones = zone_file(read("roomtones.lua"), "objects", &mut out);
	out.push(format!(
		"{{\"kind\":\"zone_files\",\"objects\":{},\"regions\":{},\"roomtones\":{}}}",
		objects.len(),
		regions.len(),
		room_tones.len()
	));
	out.push(type_counts_line("objects", &objects));
	out.push(type_counts_line("regions", &regions));
	let streets = match read("streets.xml") {
		Some(text) => read_streets(&text).map_err(|e| format!("streets.xml: {e}"))?,
		None => Vec::new(),
	};
	out.extend(streets.iter().map(street_line));
	let nav = nav_zones(&streets);
	let cells = MapFolder::open(folder_name, folder_path)
		.map_err(|e| e.to_string())?
		.cells;
	let lot = LotBounds::of_cells(cells);
	let plain = plain_zone_list(&objects, &regions, &nav, lot);
	out.push(json::object(&[
		("kind".into(), json::string("zmeta")),
		("zones".into(), plain.zones.len().to_string()),
	]));
	out.extend(plain.zones.iter().enumerate().map(|(i, z)| zone_line(i, z)));
	out.extend(plain.refused.iter().map(|text| {
		json::object(&[
			("kind".into(), json::string("refused")),
			("text".into(), json::string(text)),
		])
	}));
	let index = ZoneIndex::new(&plain.zones);
	out.extend(
		LOOKUP_SQUARES
			.iter()
			.map(|&square| lookup_line(&index, square)),
	);
	Ok(out)
}

fn zone_file(text: Option<String>, list: &str, out: &mut Vec<String>) -> Vec<Zone> {
	let Some(text) = text else {
		return Vec::new();
	};
	let file = read_zone_file(&text, list);
	out.extend(file.problems.iter().map(|p| {
		json::object(&[
			("kind".into(), json::string("zone_problem")),
			("text".into(), json::string(p)),
		])
	}));
	file.zones
}

/// The entries of a file counted by type and shape (spec Z2).
fn type_counts_line(file: &str, zones: &[Zone]) -> String {
	let mut counts: BTreeMap<String, usize> = BTreeMap::new();
	for zone in zones {
		*counts
			.entry(format!("{}|{}", zone.kind, geometry_name(zone)))
			.or_default() += 1;
	}
	let fields: Vec<(String, String)> = counts
		.iter()
		.map(|(k, v)| (k.clone(), v.to_string()))
		.collect();
	json::object(&[
		("kind".into(), json::string("zone_types")),
		("file".into(), json::string(file)),
		("counts".into(), json::object(&fields)),
	])
}

fn geometry_name(zone: &Zone) -> &'static str {
	match &zone.geometry {
		ZoneGeometry::Rectangle => "rect",
		ZoneGeometry::Polygon { .. } => "polygon",
		ZoneGeometry::Polyline { .. } => "polyline",
	}
}

fn zone_line(index: usize, zone: &Zone) -> String {
	let geometry = geometry_name(zone);
	json::object(&[
		("kind".into(), json::string("zone")),
		("i".into(), index.to_string()),
		("name".into(), json::string(&zone.name)),
		("type".into(), json::string(&zone.kind)),
		("x".into(), zone.x.to_string()),
		("y".into(), zone.y.to_string()),
		("z".into(), zone.z.to_string()),
		("w".into(), zone.width.to_string()),
		("h".into(), zone.height.to_string()),
		("geom".into(), json::string(geometry)),
		("points".into(), zone.point_value_count().to_string()),
	])
}

fn lookup_line(index: &ZoneIndex<'_>, (x, y, z): (i32, i32, i32)) -> String {
	let zones: Vec<String> = index
		.zones_at(x, y, z)
		.iter()
		.map(|zone| json::string(&format!("{}:{}", zone.kind, zone.name)))
		.collect();
	json::object(&[
		("kind".into(), json::string("zat")),
		("x".into(), x.to_string()),
		("y".into(), y.to_string()),
		("zones".into(), json::array(&zones)),
	])
}

fn street_line(street: &Street) -> String {
	let points: Vec<String> = street
		.points
		.iter()
		.map(|&(x, y)| format!("[{x},{y}]"))
		.collect();
	json::object(&[
		("kind".into(), json::string("street")),
		("name".into(), json::string(&street.name)),
		("width".into(), street.width.to_string()),
		("points".into(), json::array(&points)),
	])
}
