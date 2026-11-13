//! The light grid against the oracle's probe of a house and an open field (`spec/render/lighting-grid.md` LG2, LG3, LG11; `vision-darkening.md` VD2 to
//! VD4; `lighting.md` Li19): the colour and the four floor vertex colours of the 361 squares of the house box of the light probe (run `lgprobe-*` of
//! `tests/oracle/render/lighting/light_probe.lua`, read at noon, the player outside), made from our world and the probe's own seen flags.
//! Skipped, with a note, when the machine has no probe run or no install.

use std::path::PathBuf;

use pz_core::local_config::{oracle_install, repo_root};
use pz_light::{Light, LightArea, LightGrid};
use pz_render_shared::lighting::{FLOW_REACH_SQUARES, LevelFacts, SeenSquares};
use pz_render_shared::world::{
	ErosionSetup, RenderTables, RenderWorld, SquareArea, WorldLoad, WorldSeed, open_world,
};
use serde_json::Value;

/// The sky light at noon: full light.
const NOON_SKY: Light = Light::FULL;
/// How many squares and vertices of the box differ from the probe because a lamp of the house lights them (measured: the sources are not built).
const MISMATCHES_FROM_LAMPS_SQUARES: usize = 1;
const MISMATCHES_FROM_LAMPS_VERTICES: usize = 9;

fn probe_rows(section: &str) -> Option<Vec<Value>> {
	let motion = repo_root().join(".local/motion");
	let mut runs: Vec<PathBuf> = std::fs::read_dir(motion)
		.ok()?
		.filter_map(Result::ok)
		.map(|entry| entry.path())
		.filter(|path| {
			path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("lgprobe-"))
		})
		.collect();
	runs.sort();
	let text = std::fs::read_to_string(runs.last()?.join("mod_output.jsonl")).ok()?;
	let rows = text
		.lines()
		.filter(|line| line.starts_with('{'))
		.filter_map(|line| serde_json::from_str::<Value>(line).ok())
		.filter(|row| row["kind"] == "lg" && row["sec"] == section)
		.collect();
	Some(rows)
}

fn byte(fraction: &Value) -> u8 {
	(fraction.as_f64().expect("a light level") * 255.0 + 1e-3) as u8
}

struct Agreement {
	squares: usize,
	squares_equal: usize,
	vertices: usize,
	vertices_equal: usize,
	unequal: Vec<String>,
}

/// The probe's box of squares of a section (19 by 19 squares) from the squares of its rows: x and y from the first up to, not including, the second.
fn box_of(rows: &[Value]) -> Option<((i32, i32), (i32, i32))> {
	let extent = |key: &'static str| {
		let values = rows.iter().filter_map(move |row| row[key].as_i64()).map(|value| value as i32);
		Some((values.clone().min()?, values.max()? + 1))
	};
	let (x_low, x_high) = extent("x")?;
	let (y_low, y_high) = extent("y")?;
	Some(((x_low, y_low), (x_high, y_high)))
}

fn compare_box(section: &str) -> Option<Agreement> {
	let rows = probe_rows(section)?;
	let (box_low, box_high) = box_of(&rows)?;
	let install = oracle_install().ok()?;
	let mut world =
		open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default()).ok()?;
	let shown = LightArea::new(box_low, box_high);
	let read = shown.grown(FLOW_REACH_SQUARES + 1);
	world.ensure_area(SquareArea::new(read.low, read.high));
	let mut seen = SeenSquares::default();
	for row in rows.iter().filter(|row| row["sn"] == 1) {
		seen.mark(row["x"].as_i64()? as i32, row["y"].as_i64()? as i32, 0);
	}
	let tables = RenderTables::open(&install);
	let render_world = RenderWorld::new(&world, &tables);
	let facts = LevelFacts::of(
		&render_world,
		read,
		0,
		&seen,
		&pz_render_shared::lighting::LampRules {
			unlisted_rooms_are_dark: false,
			listed: &Default::default(),
			seed_text: "pzr",
			street_lights_are_on: false,
		},
		read,
	);
	let grid = LightGrid::compute(shown, &facts, NOON_SKY);
	let mut agreement = Agreement {
		squares: 0,
		squares_equal: 0,
		vertices: 0,
		vertices_equal: 0,
		unequal: Vec::new(),
	};
	for row in &rows {
		let (x, y) = (row["x"].as_i64()? as i32, row["y"].as_i64()? as i32);
		// the two rings of squares on the box's border have neighbours, or neighbours of neighbours, the probe did not list, whose seen flags this test
		// cannot give
		if x < box_low.0 + 2 || y < box_low.1 + 2 || x >= box_high.0 - 2 || y >= box_high.1 - 2 {
			continue;
		}
		let Some(levels) = row["li"].as_array() else {
			continue;
		};
		let want = byte(&levels[0]);
		let got = grid.square_light(x, y).map(|light| light.red);
		agreement.squares += 1;
		if got == Some(want) {
			agreement.squares_equal += 1;
		} else {
			agreement
				.unequal
				.push(format!("square ({x}, {y}): probe {want}, ours {got:?}, seen {}", row["sn"]));
		}
		let vertices = row["v"].as_array()?;
		let ours = grid.floor_vertices(x, y);
		for (corner, probe) in vertices.iter().take(4).enumerate() {
			let want = (probe.as_i64()? & 255) as u8;
			agreement.vertices += 1;
			match ours {
				Some(vertices) if vertices[corner].red == want => agreement.vertices_equal += 1,
				_ => agreement.unequal.push(format!(
					"vertex {corner} of ({x}, {y}): probe {want}, ours {:?}",
					ours.map(|v| v[corner].red)
				)),
			}
		}
	}
	Some(agreement)
}

fn report(
	section: &str,
	agreement: &Agreement,
) {
	for line in agreement.unequal.iter().take(40) {
		eprintln!("{section}: {line}");
	}
	eprintln!(
		"{section}: squares {} of {} equal, vertices {} of {} equal",
		agreement.squares_equal, agreement.squares, agreement.vertices_equal, agreement.vertices
	);
}

#[test]
fn the_squares_and_vertices_of_the_house_box_agree_with_the_probe() {
	let Some(agreement) = compare_box("house_S") else {
		eprintln!("skipped: no lgprobe run under .local/motion, or no install");
		return;
	};
	report("house", &agreement);
	// The squares that differ are lit by the lamps of the house, which the sources (`lighting-sources.md`, not built yet) light: 255 where the flow reads 239.
	assert!(
		agreement.squares - agreement.squares_equal <= MISMATCHES_FROM_LAMPS_SQUARES,
		"squares: {} of {}",
		agreement.squares_equal,
		agreement.squares
	);
	assert!(
		agreement.vertices - agreement.vertices_equal <= MISMATCHES_FROM_LAMPS_VERTICES,
		"vertices: {} of {}",
		agreement.vertices_equal,
		agreement.vertices
	);
}

#[test]
fn the_squares_and_vertices_of_the_open_field_agree_with_the_probe() {
	let Some(agreement) = compare_box("open_E") else {
		eprintln!("skipped: no lgprobe run under .local/motion, or no install");
		return;
	};
	report("field", &agreement);
	assert_eq!(
		agreement.squares_equal, agreement.squares,
		"the edge fractions and the ground of the open field"
	);
	assert_eq!(
		agreement.vertices_equal, agreement.vertices,
		"LG3 in the open: the largest of the four squares round a corner"
	);
}

/// The lamps' light made afresh, kept for the same inputs and read back from the cache is the same (the cache is an optimization only).
#[test]
fn the_kept_lamp_light_equals_the_light_made_afresh() {
	let Some(rows) = probe_rows("house_S") else {
		eprintln!("skipped: no lgprobe run under .local/motion");
		return;
	};
	let Some((box_low, box_high)) = box_of(&rows) else {
		return;
	};
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install");
		return;
	};
	let Ok(mut world) =
		open_world(&install, &ErosionSetup::default_in(&repo_root()), WorldSeed::default())
	else {
		return;
	};
	let read = LightArea::new(box_low, box_high).grown(FLOW_REACH_SQUARES + 1);
	world.ensure_area(SquareArea::new(read.low, read.high));
	let mut seen = SeenSquares::default();
	for row in rows.iter().filter(|row| row["sn"] == 1) {
		seen.mark(row["x"].as_i64().unwrap_or(0) as i32, row["y"].as_i64().unwrap_or(0) as i32, 0);
	}
	let tables = RenderTables::open(&install);
	let rules = pz_render_shared::lighting::LampRules {
		unlisted_rooms_are_dark: false,
		listed: &Default::default(),
		seed_text: "pzr",
		street_lights_are_on: false,
	};
	let light_of = |render_world: &RenderWorld<'_>| {
		let facts = LevelFacts::of(render_world, read, 0, &seen, &rules, read);
		read.squares()
			.map(|(x, y)| {
				(
					pz_light::LightSurroundings::light_of_sources(&facts, x, y),
					pz_light::LightSurroundings::light_of_rooms(&facts, x, y),
				)
			})
			.collect::<Vec<_>>()
	};
	let made = light_of(&RenderWorld::new(&world, &tables));
	let cache = pz_render_shared::world::SquareFactsCache::default();
	let kept_world = RenderWorld::new(&world, &tables).with_facts_cache(&cache);
	let first = light_of(&kept_world);
	let second = light_of(&kept_world);
	assert!(
		made.iter().any(|(sources, rooms)| !sources.is_black() || !rooms.is_black()),
		"the box has a lamp"
	);
	assert_eq!(first, made, "made once into the cache");
	assert_eq!(second, made, "read back from the cache");
}
