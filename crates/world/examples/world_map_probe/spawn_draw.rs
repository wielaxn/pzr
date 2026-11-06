//! Probe `spawn-draw`: where the engine puts new players, for harness `spawn_draw` (format in
//! `tools/parity/spawn_draw/README.md`; rules: spec `spec/data/map-extras.md` S4, quirk Q067).
//!
//! ```text
//! probe spawn-draw [--install DIR] [--out FILE]
//! ```
//!
//! The regions are the stock server's default ones read from the install. Draws use fixed seeds, so the output does
//! not change from run to run.

use std::collections::HashMap;

use pz_core::WorldRng;
use pz_data_maps::spawn_points::{SpawnRegion, SpawnSquare, read_spawn_regions};
use pz_data_options::server_start::default_spawn_regions_text;
use pz_probe_kit::ordered::Json;
use pz_world::spawn_draw::{
	SpawnRequest, SpawnRules, SpawnSwitches, all_distinct_points, choose_spawn, profession_key,
};

use crate::dump::write_lines;
use crate::extras_spawn::Files;
use crate::options;

const DEFAULT_OUTPUT: &str = ".local/engine/spawn_draw.jsonl";
const SERVER_NAME: &str = "pzr_oracle";
/// The region and profession of the oracle's 602 draws (E56).
const REGION: &str = "Muldraugh, KY";
const PROFESSION: &str = "base:unemployed";
const ORACLE_DRAWS: usize = 602;
/// Draws for the shares the compare script tests against even sharing.
const SHARE_DRAWS: usize = 20_000;
const SEED: u64 = 0x5eed_5a0e;
/// The option cases of the oracle runs: name, option text.
const OPTION_CASES: [(&str, &str); 3] = [
	("A", " 10701 , 9401 , 2"),
	("C", "10700,9400"),
	("D", "0,0,0"),
];
const OPTION_DRAWS: usize = 4;
/// Where a `center` point draws from; no stock point uses one.
const CENTER_BLOCK: (i32, i32) = (0, 0);

pub fn run(args: &[String]) -> Result<(), String> {
	let options = options::parse(args, DEFAULT_OUTPUT, &[])?;
	// The stock regions name no file of a server folder.
	let files = Files {
		install: options.install.clone(),
		server: HashMap::new(),
	};
	let regions = read_spawn_regions(&default_spawn_regions_text(SERVER_NAME), &files)
		.map_err(|e| e.to_string())?
		.regions;
	let mut lines = list_lines(&regions);
	let faithful = rules(&regions, "", SpawnSwitches::FAITHFUL);
	lines.extend(draw_lines("draw", &faithful, REGION, ORACLE_DRAWS, SEED));
	lines.push(shares_line("faithful", &faithful, REGION, SEED + 1));
	lines.push(shares_line(
		"clean",
		&rules(&regions, "", SpawnSwitches::CLEAN),
		REGION,
		SEED + 2,
	));
	lines.push(shares_line(
		"fallback_faithful",
		&faithful,
		"No such region",
		SEED + 3,
	));
	for (name, text) in OPTION_CASES {
		let rules = rules(&regions, text, SpawnSwitches::FAITHFUL);
		lines.extend(draw_lines(
			&format!("option_{name}"),
			&rules,
			REGION,
			OPTION_DRAWS,
			SEED + 4,
		));
	}
	write_lines(&options.output, lines.iter().map(String::as_str))?;
	eprintln!(
		"probe spawn-draw: {} lines written to {}",
		lines.len(),
		options.output.display()
	);
	Ok(())
}

fn rules<'a>(
	regions: &'a [SpawnRegion],
	option: &'a str,
	switches: SpawnSwitches,
) -> SpawnRules<'a> {
	SpawnRules {
		regions,
		option_text: option,
		map_center_block: CENTER_BLOCK,
		switches,
	}
}

fn request(region: &str) -> SpawnRequest<'_> {
	SpawnRequest {
		region_name: region,
		profession_id: PROFESSION,
		with_player_square: None,
		safehouse: None,
	}
}

fn triple(square: (i32, i32, i32)) -> Json {
	Json::array([square.0.into(), square.1.into(), square.2.into()])
}

fn square_triple(point: &SpawnSquare) -> Json {
	match point {
		SpawnSquare::Square(x, y, level) => triple((*x, *y, *level)),
		SpawnSquare::MapCenter => Json::text("center"),
	}
}

/// A coordinate written with one decimal place (`10701.5`, `9400.0`).
fn one_decimal(value: impl std::fmt::Display + Copy) -> Json {
	let text = format!("{value:.1}");
	Json::Float(text.parse().expect("a coordinate is a number"))
}

/// The profession list of the oracle's region in file order, and the list of all points.
fn list_lines(regions: &[SpawnRegion]) -> Vec<String> {
	let mut lines = Vec::new();
	if let Some(region) = regions.iter().find(|r| r.name == REGION) {
		let list = region.points.list_for_player(profession_key(PROFESSION));
		let squares: Vec<Json> = list
			.iter()
			.filter_map(|p| p.square())
			.map(|s| square_triple(&s))
			.collect();
		lines.push(
			Json::object([
				("kind", Json::text("list")),
				("region", Json::text(REGION)),
				("points", Json::array(squares)),
			])
			.line(),
		);
	}
	let all: Vec<Json> = all_distinct_points(regions)
		.iter()
		.map(square_triple)
		.collect();
	lines.push(
		Json::object([
			("kind", Json::text("all_points")),
			("points", Json::array(all)),
		])
		.line(),
	);
	lines
}

fn draw_lines(
	case: &str,
	rules: &SpawnRules,
	region: &str,
	count: usize,
	seed: u64,
) -> Vec<String> {
	let mut rng = WorldRng::from_seed(seed);
	(0..count)
		.map(|i| {
			let chosen = choose_spawn(rules, &request(region), &mut rng);
			let (x, y, z) = chosen.standing_position();
			Json::object([
				("kind", Json::text("draw")),
				("case", Json::text(case)),
				("i", Json::from(i)),
				(
					"spawn",
					Json::array([one_decimal(x), one_decimal(y), one_decimal(z)]),
				),
				("problems", Json::texts(&chosen.problems)),
			])
			.line()
		})
		.collect()
}

/// How often each square was drawn in `SHARE_DRAWS` draws, squares in order.
fn shares_line(case: &str, rules: &SpawnRules, region: &str, seed: u64) -> String {
	let mut rng = WorldRng::from_seed(seed);
	let mut shares: Vec<((i32, i32, i32), usize)> = Vec::new();
	for _ in 0..SHARE_DRAWS {
		let square = choose_spawn(rules, &request(region), &mut rng).square;
		match shares.iter_mut().find(|(s, _)| *s == square) {
			Some((_, n)) => *n += 1,
			None => shares.push((square, 1)),
		}
	}
	shares.sort();
	let entries = shares
		.iter()
		.map(|&(s, n)| Json::object([("square", triple(s)), ("n", Json::from(n))]));
	Json::object([
		("kind", Json::text("shares")),
		("case", Json::text(case)),
		("draws", Json::from(SHARE_DRAWS)),
		("counts", Json::array(entries)),
	])
	.line()
}
