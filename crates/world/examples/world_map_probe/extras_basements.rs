//! Probe lines for basements (harness `map_extras`; spec `spec/data/map-extras.md` B1 to B9): the stamp files,
//! the definitions, the spawn locations, the catalog, and the placement files of saved worlds checked against
//! the placement rules, plus worlds the engine places itself.

use std::collections::BTreeMap;
use std::path::Path;

use pz_data_maps::MapFolder;
use pz_data_maps::basements::{
	DefinitionSet, Placement, SavedBasements, SpawnLocation, Stamp, read_definitions,
	read_saved_basements, read_stamp, spawn_locations, write_saved_basements,
};
use pz_data_maps::zones::read_zone_file;
use pz_probe_kit::ordered::Json;
use pz_world::basements::placement::{Catalog, CatalogBasement};
use pz_world::basements::{access_placement, building_of_placement, choices_for, place_world};

const BASEMENT_STAMPS: &str = "media/binmap";
const ACCESS_STAMPS: &str = "media/basement_access";
/// Seeds of the worlds the engine places itself (the seed text is the number in decimal).
const ENGINE_WORLD_SEEDS: std::ops::Range<u64> = 1..21;

/// A number rounded to `places` decimals (the value; `serde_json` writes the shortest text that reads back).
fn fixed(value: f64, places: usize) -> Json {
	Json::Float(format!("{value:.places$}").parse().unwrap_or_default())
}

fn numbers(values: &[i32]) -> Json {
	Json::array(values.iter().map(|&v| Json::from(v)))
}

pub fn lines(
	install: &Path,
	folder_name: &str,
	saves: Option<&Path>,
) -> Result<Vec<String>, String> {
	let folder_path = install.join(pz_data_maps::MAPS_FOLDER).join(folder_name);
	let mut out = Vec::new();
	let mut stamps: BTreeMap<(bool, String), Stamp> = BTreeMap::new();
	for (is_access, relative) in [(false, BASEMENT_STAMPS), (true, ACCESS_STAMPS)] {
		out.extend(stamp_lines(
			&install.join(relative),
			is_access,
			&mut stamps,
		)?);
	}
	let definitions = definitions_of(&folder_path, &mut out)?;
	let locations = locations_of(&folder_path, &mut out);
	let catalog = Catalog::build(
		&definitions,
		&|name| stamps.get(&(false, name.to_owned())).cloned(),
		&|name| stamps.get(&(true, name.to_owned())).cloned(),
	);
	out.push(
		Json::object([
			("kind", Json::text("catalog")),
			("basements", Json::from(catalog.basements.len())),
			("access", Json::from(catalog.access.len())),
			("left_out", Json::texts(&catalog.left_out)),
		])
		.line(),
	);
	let cells: std::collections::HashSet<(i32, i32)> = MapFolder::open(folder_name, &folder_path)
		.map_err(|e| e.to_string())?
		.cells
		.into_iter()
		.collect();
	let in_map = |cell: (i32, i32)| cells.contains(&cell);
	if let Some(dir) = saves {
		out.extend(save_lines(dir, &locations, &catalog, &stamps, &in_map)?);
	}
	out.extend(world_lines(&locations, &catalog, &in_map));
	Ok(out)
}

fn stamp_lines(
	dir: &Path,
	is_access: bool,
	stamps: &mut BTreeMap<(bool, String), Stamp>,
) -> Result<Vec<String>, String> {
	let mut names: Vec<String> = std::fs::read_dir(dir)
		.map_err(|e| format!("cannot read {}: {e}", dir.display()))?
		.filter_map(|entry| {
			entry
				.ok()?
				.file_name()
				.to_str()?
				.strip_suffix(".pzby")
				.map(str::to_owned)
		})
		.collect();
	names.sort();
	let kind = if is_access { "access" } else { "basement" };
	let mut out = Vec::new();
	for name in names {
		let bytes = std::fs::read(dir.join(format!("{name}.pzby"))).map_err(|e| e.to_string())?;
		match read_stamp(&bytes) {
			Ok(stamp) => {
				out.push(stamp_line(kind, &name, &stamp));
				stamps.insert((is_access, name), stamp);
			}
			Err(error) => out.push(
				Json::object([
					("kind", Json::text("stamp")),
					("table", Json::text(kind)),
					("name", Json::text(&name)),
					("error", Json::text(&error.message)),
				])
				.line(),
			),
		}
	}
	Ok(out)
}

fn stamp_line(kind: &str, name: &str, stamp: &Stamp) -> String {
	let rooms: Vec<Json> = stamp
		.rooms
		.iter()
		.map(|room| {
			let rects = room
				.rects
				.iter()
				.map(|r| numbers(&[r.x, r.y, r.width, r.height]));
			let objects = room
				.meta_objects
				.iter()
				.map(|o| numbers(&[o.kind, o.x, o.y]));
			Json::array([
				Json::text(&room.name),
				Json::from(room.level),
				Json::array(rects),
				Json::array(objects),
			])
		})
		.collect();
	let buildings = stamp.buildings.iter().map(|b| numbers(b));
	let mut masks: BTreeMap<i32, usize> = BTreeMap::new();
	for square in stamp.squares.iter().filter(|s| s.keep_mask != 0) {
		*masks.entry(square.keep_mask).or_default() += 1;
	}
	let mask_fields = masks.iter().map(|(k, v)| (k.to_string(), Json::from(*v)));
	let tile_refs: usize = stamp.squares.iter().map(|s| s.tiles.len()).sum();
	let tiled = stamp.squares.iter().filter(|s| !s.tiles.is_empty()).count();
	Json::object([
		("kind", Json::text("stamp")),
		("table", Json::text(kind)),
		("name", Json::text(name)),
		("tiles", Json::texts(&stamp.tiles)),
		("width_chunks", Json::from(stamp.width_chunks)),
		("height_chunks", Json::from(stamp.height_chunks)),
		("levels", Json::from(stamp.levels)),
		("rooms", Json::array(rooms)),
		("buildings", Json::array(buildings)),
		("tiled_squares", Json::from(tiled)),
		("tile_refs", Json::from(tile_refs)),
		("masks", Json::object(mask_fields)),
	])
	.line()
}

fn definitions_of(folder_path: &Path, out: &mut Vec<String>) -> Result<DefinitionSet, String> {
	let text = std::fs::read(folder_path.join("basements.lua"))
		.map(|b| String::from_utf8_lossy(&b).into_owned())
		.map_err(|e| format!("basements.lua: {e}"))?;
	let registrations = read_definitions(&text).map_err(|e| format!("basements.lua: {e}"))?;
	let set = registrations.sets.into_iter().next().unwrap_or_default();
	out.push(
		Json::object([
			("kind", Json::text("definitions")),
			("map_id", Json::text(&set.map_id)),
			("basements", Json::from(set.basements.len())),
			("access", Json::from(set.access.len())),
			(
				"spawn_location_tables",
				Json::from(set.spawn_location_tables.len()),
			),
			("problems", Json::from(registrations.problems.len())),
		])
		.line(),
	);
	for (table, list) in [("basement", &set.basements), ("access", &set.access)] {
		for d in list {
			out.push(
				Json::object([
					("kind", Json::text("definition")),
					("table", Json::text(table)),
					("name", Json::text(&d.name)),
					("width", Json::from(d.width)),
					("height", Json::from(d.height)),
					("stair_x", Json::from(d.stair_x)),
					("stair_y", Json::from(d.stair_y)),
					(
						"north",
						Json::from(
							d.stair_direction == pz_data_maps::basements::StairDirection::North,
						),
					),
				])
				.line(),
			);
		}
	}
	Ok(set)
}

fn locations_of(folder_path: &Path, out: &mut Vec<String>) -> Vec<SpawnLocation> {
	let text = std::fs::read(folder_path.join("objects.lua"))
		.map(|b| String::from_utf8_lossy(&b).into_owned())
		.unwrap_or_default();
	let locations = spawn_locations(&read_zone_file(&text, "objects").zones);
	for l in &locations {
		out.push(
			Json::object([
				("kind", Json::text("location")),
				("x", Json::from(l.x)),
				("y", Json::from(l.y)),
				("z", Json::from(l.z)),
				("w", Json::from(l.width)),
				("h", Json::from(l.height)),
				("stair_x", Json::from(l.stair_x)),
				("stair_y", Json::from(l.stair_y)),
				(
					"north",
					Json::from(l.direction == pz_data_maps::basements::StairDirection::North),
				),
				("access", l.access.as_deref().map_or(Json::Null, Json::text)),
			])
			.line(),
		);
	}
	locations
}

/// How a saved world compares with the rules, summed over its locations.
#[derive(Default)]
struct SaveCheck {
	placed: usize,
	chosen_not_offered: usize,
	left_empty_with_choices: usize,
	wrong_access: usize,
	out_of_order: usize,
	/// For the uniformity statistics: (rank + 0.5) / k and its expected variance, per drawn location with k >= 2.
	rank_samples: Vec<(f64, f64)>,
	/// Probability that the first choice was drawn, for the same locations.
	first_choice_expectations: Vec<f64>,
	first_choice_hits: usize,
}

fn save_lines(
	dir: &Path,
	locations: &[SpawnLocation],
	catalog: &Catalog,
	stamps: &BTreeMap<(bool, String), Stamp>,
	in_map: &dyn Fn((i32, i32)) -> bool,
) -> Result<Vec<String>, String> {
	let mut files: Vec<_> = std::fs::read_dir(dir)
		.map_err(|e| format!("cannot read {}: {e}", dir.display()))?
		.filter_map(|e| e.ok().map(|e| e.path()))
		.filter(|p| p.extension().is_some_and(|x| x == "bin"))
		.collect();
	files.sort();
	let mut out = Vec::new();
	let mut ranks: Vec<(f64, f64)> = Vec::new();
	let mut first_expect = 0.0;
	let mut first_var = 0.0;
	let mut first_hits = 0usize;
	for path in files {
		let name = path
			.file_name()
			.and_then(|n| n.to_str())
			.unwrap_or("")
			.to_owned();
		let bytes = std::fs::read(&path).map_err(|e| e.to_string())?;
		let saved = match read_saved_basements(&bytes) {
			Ok(saved) => saved,
			Err(error) => {
				out.push(
					Json::object([
						("kind", Json::text("save")),
						("file", Json::text(&name)),
						("error", Json::text(&error.message)),
					])
					.line(),
				);
				continue;
			}
		};
		let roundtrip = write_saved_basements(&saved) == bytes;
		let check = check_save(&saved, locations, catalog, in_map);
		let buildings_equal = buildings_match(&saved, stamps);
		ranks.extend(check.rank_samples.iter().copied());
		first_hits += check.first_choice_hits;
		for p in &check.first_choice_expectations {
			first_expect += p;
			first_var += p * (1.0 - p);
		}
		out.push(
			Json::object([
				("kind", Json::text("save")),
				("file", Json::text(&name)),
				("placements", Json::from(saved.placements.len())),
				("buildings", Json::from(saved.buildings.len())),
				("roundtrip", Json::from(roundtrip)),
				("placed", Json::from(check.placed)),
				("chosen_not_offered", Json::from(check.chosen_not_offered)),
				(
					"left_empty_with_choices",
					Json::from(check.left_empty_with_choices),
				),
				("wrong_access", Json::from(check.wrong_access)),
				("out_of_order", Json::from(check.out_of_order)),
				("buildings_equal", Json::from(buildings_equal)),
			])
			.line(),
		);
	}
	let n = ranks.len() as f64;
	let sum: f64 = ranks.iter().map(|(u, _)| u - 0.5).sum();
	let variance: f64 = ranks.iter().map(|(_, v)| v).sum();
	out.push(
		Json::object([
			("kind", Json::text("save_draws")),
			("samples", Json::from(ranks.len())),
			(
				"rank_z",
				fixed(
					if variance > 0.0 {
						sum / variance.sqrt()
					} else {
						0.0
					},
					4,
				),
			),
			("first_hits", Json::from(first_hits)),
			("first_expected", fixed(first_expect, 3)),
			(
				"first_z",
				fixed(
					if first_var > 0.0 {
						(first_hits as f64 - first_expect) / first_var.sqrt()
					} else {
						0.0
					},
					4,
				),
			),
			("samples_checked", Json::from(n)),
		])
		.line(),
	);
	Ok(out)
}

/// Replays a saved world against the rules: location by location in zone order, the earlier saved basements
/// are the ones already placed.
fn check_save(
	saved: &SavedBasements,
	locations: &[SpawnLocation],
	catalog: &Catalog,
	in_map: &dyn Fn((i32, i32)) -> bool,
) -> SaveCheck {
	let mut check = SaveCheck::default();
	let mut placed: Vec<Placement> = Vec::new();
	let mut next = 0;
	let mut last_location = None;
	let by_name: BTreeMap<&str, &CatalogBasement> = catalog
		.basements
		.iter()
		.map(|b| (b.definition.name.as_str(), b))
		.collect();
	let empty_world = saved.placements.is_empty();
	for (index, location) in locations.iter().enumerate() {
		let choices = choices_for(location, catalog, &placed, in_map);
		let saved_here = saved.placements.get(next).filter(|p| {
			by_name.get(p.name.as_str()).is_some_and(|b| {
				p.z < 0
					&& (p.x + b.definition.stair_x, p.y + b.definition.stair_y)
						== (location.stair_x, location.stair_y)
			})
		});
		let Some(chosen) = saved_here else {
			if !choices.is_empty() && !empty_world {
				check.left_empty_with_choices += 1;
			}
			continue;
		};
		next += 1;
		check.placed += 1;
		if last_location.is_some_and(|last| last > index) {
			check.out_of_order += 1;
		}
		last_location = Some(index);
		match choices
			.iter()
			.position(|b| b.definition.name == chosen.name)
		{
			None => check.chosen_not_offered += 1,
			Some(rank) if choices.len() >= 2 => {
				let k = choices.len() as f64;
				check
					.rank_samples
					.push(((rank as f64 + 0.5) / k, (k * k - 1.0) / (12.0 * k * k)));
				check.first_choice_expectations.push(1.0 / k);
				check.first_choice_hits += usize::from(rank == 0);
			}
			Some(_) => {}
		}
		placed.push(chosen.clone());
		let expected_access = by_name
			.get(chosen.name.as_str())
			.and_then(|entry| access_placement(location, catalog, (chosen, entry)));
		match (
			expected_access,
			saved.placements.get(next).filter(|p| p.z >= 0),
		) {
			(Some(expected), Some(found)) if &expected == found => next += 1,
			(None, None) => {}
			(None, Some(found)) if !is_access_of(location, found) => {}
			_ => {
				check.wrong_access += 1;
				if saved.placements.get(next).is_some_and(|p| p.z >= 0) {
					next += 1;
				}
			}
		}
	}
	if next != saved.placements.len() {
		check.out_of_order += saved.placements.len() - next;
	}
	check
}

fn is_access_of(_location: &SpawnLocation, _placement: &Placement) -> bool {
	false
}

/// B7, B9: the buildings the placements made, rooms in any order within a building, equal the saved list.
fn buildings_match(saved: &SavedBasements, stamps: &BTreeMap<(bool, String), Stamp>) -> bool {
	let mut made = Vec::new();
	for placement in &saved.placements {
		let Some(stamp) = stamps.get(&(placement.z >= 0, placement.name.clone())) else {
			return false;
		};
		made.extend(building_of_placement(stamp, placement));
	}
	let normal = |rooms: &[pz_data_maps::basements::SavedRoom]| {
		let mut rooms: Vec<_> = rooms
			.iter()
			.map(|r| (r.level, r.name.clone(), r.rects.clone()))
			.collect();
		rooms.sort();
		rooms
	};
	made.len() == saved.buildings.len()
		&& made
			.iter()
			.zip(&saved.buildings)
			.all(|(a, b)| normal(&a.rooms) == normal(&b.rooms))
}

fn world_lines(
	locations: &[SpawnLocation],
	catalog: &Catalog,
	in_map: &dyn Fn((i32, i32)) -> bool,
) -> Vec<String> {
	ENGINE_WORLD_SEEDS
		.map(|seed| {
			let placed = place_world(&seed.to_string(), locations, catalog, in_map);
			let basements = placed.iter().filter(|p| p.z < 0).count();
			let again = SavedBasements {
				placements: placed.clone(),
				buildings: Vec::new(),
			};
			let legal = check_save(&again, locations, catalog, in_map);
			Json::object([
				("kind", Json::text("engine_world")),
				("seed", Json::Int(seed as i64)),
				("placements", Json::from(placed.len())),
				("basements", Json::from(basements)),
				("chosen_not_offered", Json::from(legal.chosen_not_offered)),
				(
					"left_empty_with_choices",
					Json::from(legal.left_empty_with_choices),
				),
				("wrong_access", Json::from(legal.wrong_access)),
				("out_of_order", Json::from(legal.out_of_order)),
			])
			.line()
		})
		.collect()
}
