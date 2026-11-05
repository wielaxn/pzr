//! Probe `map-basements`: the engine's basement placement, buildings and stamped chunks for harness
//! `map_basements` (format: `tools/parity/map_basements/README.md`; rules: spec `spec/data/map-extras.md` B6 to B9).
//!
//! ```text
//! probe map-basements --golden RUN_DIR [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...]
//!                     [--locations-lua FILE] [--saves DIR] [--placements seed|file]
//! ```
//!
//! The golden run folder gives the world's seed text (`map_worldgen.bin`), the saved placement file
//! (`map_basements.bin`) and the chunks the oracle created (the chunk lines of `snapshots.jsonl`; which chunks to
//! create is the scenario's choice, not a game rule). The engine draws the placements from the seed text, makes
//! the buildings, creates and stamps the chunks, and writes the same lines as the oracle. `--locations-lua` is a
//! mod file whose `Events.OnLoadMapZones` body registers extra spawn locations (experiment E52). `--saves` is a
//! folder of saved placement files with `seeds.jsonl`: each world's placement is drawn from its seed text.
//! `--placements file` builds the world from the saved placement file (a world that already has it, B9) instead of
//! the draw from the seed text (the default).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pz_data::maps::basements::{
	Catalog, Placement, SavedBasements, SpawnLocation, Stamp, StampTiles, place_buildings,
	place_world, read_definitions, read_saved_basements, read_stamp, spawn_locations, stamp_chunk,
};
use pz_data::maps::objects::create_chunk;
use pz_data::maps::zones::read_zone_file;
use pz_data::maps::{DEFAULT_MAP_SETTING, MetaGrid, open_map_folders};
use pz_probe_kit::json;

use crate::dump::write_lines;
use crate::map_lines::{building_lines, cell_line, chunk_lines, meta_line};
use crate::maps::{load_sprites, map_roots};
use crate::options;

const DEFAULT_OUTPUT: &str = ".local/engine/map_basements.jsonl";
const BASEMENT_STAMPS: &str = "media/binmap";
const ACCESS_STAMPS: &str = "media/basement_access";
const PLACEMENT_FILE: &str = "map_basements.bin";
const WORLD_FILE: &str = "map_worldgen.bin";
const SNAPSHOTS_FILE: &str = "snapshots.jsonl";
const SEEDS_FILE: &str = "seeds.jsonl";
const MOD_FUNCTION_START: &str = "Events.OnLoadMapZones.Add(function";
const MOD_FUNCTION_END: &str = "end)";
const CHUNK_LINE_MARK: &str = "\"kind\":\"chunk\"";

pub fn run(args: &[String]) -> Result<(), String> {
	let flags = ["--golden", "--locations-lua", "--saves", "--placements"];
	let options = options::parse(args, DEFAULT_OUTPUT, &flags)?;
	let golden = PathBuf::from(
		options
			.extra
			.get("--golden")
			.ok_or("--golden RUN_DIR is required")?,
	);
	let found =
		open_map_folders(DEFAULT_MAP_SETTING, &map_roots(&options)).map_err(|e| e.to_string())?;
	let mut grid = MetaGrid::load(found.folders);
	let stamps = load_stamps(&options.install)?;
	let folder = options
		.install
		.join(pz_data::maps::MAPS_FOLDER)
		.join(DEFAULT_MAP_SETTING);
	let (catalog, locations) = catalog_and_locations(
		&folder,
		&stamps,
		options.extra.get("--locations-lua").map(Path::new),
	)?;
	let cells: std::collections::HashSet<_> = grid.cells.keys().copied().collect();
	let in_map = |cell: (i32, i32)| cells.contains(&cell);
	let mut lines = Vec::new();
	if let Some(dir) = options.extra.get("--saves") {
		lines.extend(saved_world_lines(
			Path::new(dir),
			&locations,
			&catalog,
			&in_map,
		)?);
	}
	let seed = read_world_seed(&std::fs::read(golden.join(WORLD_FILE)).map_err(|e| e.to_string())?)
		.ok_or("map_worldgen.bin holds no seed text")?;
	let saved = read_saved_basements(
		&std::fs::read(golden.join(PLACEMENT_FILE)).map_err(|e| e.to_string())?,
	)
	.map_err(|e| e.to_string())?;
	let drawn = place_world(&seed, &locations, &catalog, &in_map);
	let placements = match options.extra.get("--placements").map(String::as_str) {
		None | Some("seed") => drawn.clone(),
		Some("file") => saved.placements.clone(),
		Some(other) => return Err(format!("--placements takes seed or file, not {other}")),
	};
	let tiles = stamp_tiles(&stamps);
	let lookup = |p: &Placement| stamps_for(&tiles, p);
	let stamp_of = |p: &Placement| stamps_for(&stamps, p);
	let built = place_buildings(&mut grid, &placements, &stamp_of);
	lines.push(object(vec![
		("kind", json::string("placements")),
		("seed", json::string(&seed)),
		("count", drawn.len().to_string()),
		("saved_count", saved.placements.len().to_string()),
		("equal", (drawn == saved.placements).to_string()),
		(
			"first_difference",
			first_difference(&drawn, &saved).to_string(),
		),
		(
			"world_from",
			json::string(
				options
					.extra
					.get("--placements")
					.map_or("seed", String::as_str),
			),
		),
	]));
	lines.push(object(vec![
		("kind", json::string("buildings_made")),
		("created", built.created.len().to_string()),
		("saved", saved.buildings.len().to_string()),
		("equal", (built.created == saved.buildings).to_string()),
		("added", built.added.to_string()),
		("merged", built.merged.to_string()),
		("merged_across_cells", built.merged_across_cells.to_string()),
		("moved_to_lower_cell", built.moved_to_lower_cell.to_string()),
		("lost", built.lost.to_string()),
		("outside_the_map", built.outside_the_map.to_string()),
	]));
	lines.push(meta_line(&found.lot_directories, &grid));
	let order: Vec<String> = grid
		.listed_buildings()
		.map(|b| json::string(&b.id.to_string()))
		.collect();
	lines.push(object(vec![
		("kind", json::string("order")),
		("buildings", json::array(&order)),
	]));
	for building in grid.listed_buildings() {
		lines.extend(building_lines(&grid, building));
	}
	let mut cell_list: Vec<(i32, i32)> = grid.cells.keys().copied().collect();
	cell_list.sort_by_key(|c| (c.1, c.0));
	lines.extend(cell_list.iter().map(|&c| cell_line(&grid, c)));
	let mut sprites = load_sprites(&options)?;
	let mut problems = 0;
	for (&(wy, wx), why) in &golden_chunks(&golden.join(SNAPSHOTS_FILE))? {
		let mut created = create_chunk(&grid, &mut sprites, (wx, wy));
		stamp_chunk(&mut created, &mut sprites, (wx, wy), &placements, &lookup);
		problems += created.problems.len();
		lines.extend(chunk_lines(&grid, &sprites, (wx, wy), why, &created));
	}
	write_lines(&options.output, lines.iter().map(String::as_str))?;
	eprintln!(
		"probe map-basements: {} lines ({} placements, {} added, {} merged, {problems} chunk problems) written to {}",
		lines.len(),
		placements.len(),
		built.added,
		built.merged,
		options.output.display()
	);
	Ok(())
}

fn object(fields: Vec<(&str, String)>) -> String {
	let fields: Vec<(String, String)> =
		fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
	json::object(&fields)
}

/// Every stamp file of the install by file stem; basements and access stamps have different names.
fn load_stamps(install: &Path) -> Result<BTreeMap<String, Stamp>, String> {
	let mut stamps = BTreeMap::new();
	for relative in [BASEMENT_STAMPS, ACCESS_STAMPS] {
		let dir = install.join(relative);
		let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
		for entry in entries.filter_map(Result::ok) {
			let path = entry.path();
			let Some(name) = path
				.file_name()
				.and_then(|n| n.to_str())
				.and_then(|n| n.strip_suffix(".pzby"))
			else {
				continue;
			};
			if let Ok(stamp) = std::fs::read(&path)
				.map_err(|e| e.to_string())
				.and_then(|bytes| read_stamp(&bytes).map_err(|e| e.to_string()))
			{
				stamps.insert(name.to_owned(), stamp);
			}
		}
	}
	Ok(stamps)
}

fn stamps_for<'a, T>(stamps: &'a BTreeMap<String, T>, placement: &Placement) -> Option<&'a T> {
	stamps.get(&placement.name)
}

fn stamp_tiles(stamps: &BTreeMap<String, Stamp>) -> BTreeMap<String, StampTiles<'_>> {
	stamps
		.iter()
		.map(|(name, stamp)| (name.clone(), StampTiles::new(stamp)))
		.collect()
}

/// The catalog of the folder's definitions and the locations in registration order: the zones of `objects.lua`,
/// then what `basements.lua` registers, then what the extra mod file registers.
fn catalog_and_locations(
	folder: &Path,
	stamps: &BTreeMap<String, Stamp>,
	extra_lua: Option<&Path>,
) -> Result<(Catalog, Vec<SpawnLocation>), String> {
	let read_text = |path: &Path| {
		std::fs::read(path)
			.map(|b| String::from_utf8_lossy(&b).into_owned())
			.map_err(|e| format!("{}: {e}", path.display()))
	};
	let registrations = read_definitions(&read_text(&folder.join("basements.lua"))?)
		.map_err(|e| format!("basements.lua: {e}"))?;
	let set = registrations.sets.into_iter().next().unwrap_or_default();
	let catalog = Catalog::build(&set, &|name| stamps.get(name).cloned(), &|name| {
		stamps.get(name).cloned()
	});
	let objects = read_text(&folder.join("objects.lua"))?;
	let mut locations = spawn_locations(&read_zone_file(&objects, "objects").zones);
	locations.extend(set.spawn_locations);
	if let Some(path) = extra_lua {
		let body = function_body(&read_text(path)?);
		let extra = read_definitions(&body).map_err(|e| format!("{}: {e}", path.display()))?;
		locations.extend(
			extra
				.sets
				.into_iter()
				.filter(|s| s.map_id == DEFAULT_MAP_SETTING)
				.flat_map(|s| s.spawn_locations),
		);
	}
	Ok((catalog, locations))
}

/// The lines of the `Events.OnLoadMapZones.Add(function() ... end)` block of a mod file.
fn function_body(text: &str) -> String {
	text.lines()
		.skip_while(|l| !l.contains(MOD_FUNCTION_START))
		.skip(1)
		.take_while(|l| l.trim() != MOD_FUNCTION_END)
		.collect::<Vec<_>>()
		.join("\n")
}

/// `map_worldgen.bin`: the magic `WGEN`, a 4-byte number, then the seed text with a 16-bit length.
fn read_world_seed(bytes: &[u8]) -> Option<String> {
	if bytes.get(..4)? != b"WGEN" {
		return None;
	}
	let length = usize::from(u16::from_be_bytes([*bytes.get(8)?, *bytes.get(9)?]));
	Some(String::from_utf8_lossy(bytes.get(10..10 + length)?).into_owned())
}

fn first_difference(drawn: &[Placement], saved: &SavedBasements) -> i64 {
	let at = drawn
		.iter()
		.zip(&saved.placements)
		.position(|(a, b)| a != b)
		.or_else(|| {
			(drawn.len() != saved.placements.len()).then(|| drawn.len().min(saved.placements.len()))
		});
	at.map_or(-1, |n| n as i64)
}

/// The chunks the golden run created, keyed (wy, wx) so they are created in the oracle's order, with the reason
/// the oracle gave.
fn golden_chunks(snapshots: &Path) -> Result<BTreeMap<(i32, i32), String>, String> {
	let text =
		std::fs::read_to_string(snapshots).map_err(|e| format!("{}: {e}", snapshots.display()))?;
	let mut chunks = BTreeMap::new();
	for line in text.lines().filter(|l| l.contains(CHUNK_LINE_MARK)) {
		let (Some(wx), Some(wy), Some(why)) = (
			number_after(line, "\"wx\":"),
			number_after(line, "\"wy\":"),
			text_after(line, "\"why\":\""),
		) else {
			return Err(format!("unreadable chunk line: {line}"));
		};
		chunks.insert((wy, wx), why.to_owned());
	}
	Ok(chunks)
}

fn number_after(line: &str, key: &str) -> Option<i32> {
	let rest = &line[line.find(key)? + key.len()..];
	let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '-'))?;
	rest[..end].parse().ok()
}

fn text_after<'a>(line: &'a str, key: &str) -> Option<&'a str> {
	let rest = &line[line.find(key)? + key.len()..];
	rest.split('"').next()
}

/// One line per saved world with a known seed: the placement drawn from the seed text against the file.
fn saved_world_lines(
	dir: &Path,
	locations: &[SpawnLocation],
	catalog: &Catalog,
	in_map: &dyn Fn((i32, i32)) -> bool,
) -> Result<Vec<String>, String> {
	let seeds = std::fs::read_to_string(dir.join(SEEDS_FILE))
		.map_err(|e| format!("{}: {e}", dir.join(SEEDS_FILE).display()))?;
	let mut out = Vec::new();
	for entry in seeds.lines().filter(|l| !l.trim().is_empty()) {
		let (Some(run), Some(seed)) = (text_after(entry, "\"run\": \""), json_text(entry, "seed"))
		else {
			return Err(format!("unreadable seed line: {entry}"));
		};
		let bytes = std::fs::read(dir.join(format!("{run}.bin"))).map_err(|e| e.to_string())?;
		let saved = read_saved_basements(&bytes).map_err(|e| e.to_string())?;
		let drawn = place_world(&seed, locations, catalog, in_map);
		out.push(object(vec![
			("kind", json::string("saved_world")),
			("run", json::string(run)),
			("seed", json::string(&seed)),
			("count", drawn.len().to_string()),
			("saved_count", saved.placements.len().to_string()),
			("equal", (drawn == saved.placements).to_string()),
		]));
	}
	Ok(out)
}

/// The value of a text key of a one-line JSON object whose text has no escapes beyond `\"` and `\\`.
fn json_text(line: &str, key: &str) -> Option<String> {
	let marker = format!("\"{key}\": \"");
	let rest = &line[line.find(&marker)? + marker.len()..];
	let mut text = String::new();
	let mut chars = rest.chars();
	while let Some(c) = chars.next() {
		match c {
			'"' => return Some(text),
			'\\' => text.push(chars.next()?),
			other => text.push(other),
		}
	}
	None
}
