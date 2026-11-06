//! Probe lines for the in-game map's vector files (harness `map_extras`; spec `spec/data/map-extras.md` V2).

use std::path::Path;

use pz_data_maps::worldmap::{WorldMap, WorldMapFeature, read_world_map};
use pz_probe_kit::ordered::Json;

/// The vector files of a map folder.
const FILES: [&str; 2] = ["worldmap", "worldmap-forest"];
/// FNV-1a, 64 bits: offset basis and prime (public constants).
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn fnv(hash: u64, bytes: &[u8]) -> u64 {
	bytes
		.iter()
		.fold(hash, |h, &b| (h ^ u64::from(b)).wrapping_mul(FNV_PRIME))
}

/// The feature as one text line: type, rings of points, properties in file order.
fn feature_text(feature: &WorldMapFeature) -> String {
	let rings: Vec<String> = feature
		.rings
		.iter()
		.map(|ring| {
			ring.iter()
				.map(|(x, y)| format!("{x},{y}"))
				.collect::<Vec<_>>()
				.join(" ")
		})
		.collect();
	let properties: Vec<String> = feature
		.properties
		.iter()
		.map(|(k, v)| format!("{k}={v}"))
		.collect();
	format!(
		"{}|{}|{}",
		feature.geometry_type,
		rings.join(";"),
		properties.join(",")
	)
}

pub fn lines(folder_path: &Path) -> Result<Vec<String>, String> {
	let mut out = Vec::new();
	for stem in FILES {
		let path = folder_path.join(format!("{stem}.xml.bin"));
		let Ok(bytes) = std::fs::read(&path) else {
			continue;
		};
		let map = read_world_map(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
		out.push(summary_line(stem, &map));
		for cell in &map.cells {
			let mut hash = FNV_OFFSET;
			let mut points = 0;
			for feature in &cell.features {
				hash = fnv(hash, feature_text(feature).as_bytes());
				hash = fnv(hash, b"\n");
				points += feature.rings.iter().map(Vec::len).sum::<usize>();
			}
			out.push(
				Json::object([
					("kind", Json::text("worldmap_cell")),
					("file", Json::text(stem)),
					("x", Json::from(cell.x)),
					("y", Json::from(cell.y)),
					("features", Json::from(cell.features.len())),
					("points", Json::from(points)),
					("hash", Json::text(format!("{hash:016x}"))),
				])
				.line(),
			);
		}
	}
	Ok(out)
}

fn summary_line(stem: &str, map: &WorldMap) -> String {
	let features: usize = map.cells.iter().map(|c| c.features.len()).sum();
	let points: usize = map
		.cells
		.iter()
		.flat_map(|c| c.features.iter())
		.map(|f| f.rings.iter().map(Vec::len).sum::<usize>())
		.sum();
	let mut keys: Vec<&str> = map
		.cells
		.iter()
		.flat_map(|c| c.features.iter())
		.flat_map(|f| f.properties.iter().map(|(k, _)| k.as_str()))
		.collect();
	keys.sort_unstable();
	keys.dedup();
	Json::object([
		("kind", Json::text("worldmap")),
		("file", Json::text(stem)),
		("cell_squares", Json::from(map.cell_squares)),
		("width", Json::from(map.width_cells)),
		("height", Json::from(map.height_cells)),
		("strings", Json::from(map.strings.len())),
		("cells", Json::from(map.cells.len())),
		("features", Json::from(features)),
		("points", Json::from(points)),
		("keys", Json::from(keys.len())),
		("trailing", Json::from(map.trailing_bytes)),
	])
	.line()
}
