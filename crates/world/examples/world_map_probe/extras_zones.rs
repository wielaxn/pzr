//! Probe lines for the zone tables, the street file and the plain zone list (harness `map_extras`; spec
//! `spec/data/map-extras.md` Z1 to Z11, N1, N2).

use std::collections::BTreeMap;
use std::path::Path;

use pz_data_maps::MapFolder;
use pz_data_maps::zones::{
	LotBounds, Street, Zone, ZoneGeometry, ZoneIndex, nav_zones, plain_zone_list, read_streets,
	read_zone_file,
};
use pz_probe_kit::ordered::Json;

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
	out.push(
		Json::object([
			("kind", Json::text("zone_files")),
			("objects", Json::from(objects.len())),
			("regions", Json::from(regions.len())),
			("roomtones", Json::from(room_tones.len())),
		])
		.line(),
	);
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
	out.push(
		Json::object([
			("kind", Json::text("zmeta")),
			("zones", Json::from(plain.zones.len())),
		])
		.line(),
	);
	out.extend(plain.zones.iter().enumerate().map(|(i, z)| zone_line(i, z)));
	out.extend(plain.refused.iter().map(|text| {
		Json::object([("kind", Json::text("refused")), ("text", Json::text(text))]).line()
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
		Json::object([
			("kind", Json::text("zone_problem")),
			("text", Json::text(p)),
		])
		.line()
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
	let fields: Vec<(String, Json)> = counts
		.iter()
		.map(|(k, v)| (k.clone(), Json::from(*v)))
		.collect();
	Json::object([
		("kind", Json::text("zone_types")),
		("file", Json::text(file)),
		("counts", Json::object(fields)),
	])
	.line()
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
	Json::object([
		("kind", Json::text("zone")),
		("i", Json::from(index)),
		("name", Json::text(&zone.name)),
		("type", Json::text(&zone.kind)),
		("x", Json::from(zone.x)),
		("y", Json::from(zone.y)),
		("z", Json::from(zone.z)),
		("w", Json::from(zone.width)),
		("h", Json::from(zone.height)),
		("geom", Json::text(geometry)),
		("points", Json::from(zone.point_value_count())),
	])
	.line()
}

fn lookup_line(index: &ZoneIndex<'_>, (x, y, z): (i32, i32, i32)) -> String {
	let zones: Vec<Json> = index
		.zones_at(x, y, z)
		.iter()
		.map(|zone| Json::text(format!("{}:{}", zone.kind, zone.name)))
		.collect();
	Json::object([
		("kind", Json::text("zat")),
		("x", Json::from(x)),
		("y", Json::from(y)),
		("zones", Json::array(zones)),
	])
	.line()
}

fn street_line(street: &Street) -> String {
	let points: Vec<Json> = street
		.points
		.iter()
		.map(|&(x, y)| Json::array([Json::from(x), Json::from(y)]))
		.collect();
	Json::object([
		("kind", Json::text("street")),
		("name", Json::text(&street.name)),
		("width", Json::from(street.width)),
		("points", Json::array(points)),
	])
	.line()
}
