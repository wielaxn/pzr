//! The path finder against the oracle's own routes (the goldens `.local/golden/zombies/NAV2_*`), for the case files where the rules
//! reproduce the oracle's lengths exactly. The full comparison, with the player's ties and the open items, is the `nav_paths`
//! harness (`python3 tools/parity.py run nav_paths`). Skipped, with a note, when the goldens or the generated case files are missing.

#[path = "../examples/nav_probe/scenario.rs"]
#[allow(dead_code)]
mod scenario;

use std::path::PathBuf;

use pz_nav::{Actor, PathFinder, PathRequest, PathStatus, Route, lone_request_delay};
use pz_probe_kit::config::repo_root;
use pz_world::view::SquarePos;
use serde_json::Value;

const LENGTH_TOLERANCE: f64 = 0.002;
/// Case files whose every route, zombie's and player's, has the oracle's result, updates and length.
const EXACT_FILES: [&str; 13] = [
	"arena_open",
	"arena_walls",
	"arena_blocks",
	"arena_rooms",
	"arena_los_tight",
	"arena_corner",
	"arena_corner_solid",
	"arena_openings",
	"arena_loops",
	"arena_hairpin",
	"arena_characters",
	"arena_failures",
	"arena_diag_pieces",
];
/// Case files where the zombie's routes are exact; the player's differ in a few ties of the grid route (spec N11).
const ZOMBIE_EXACT_FILES: [&str; 4] = [
	"arena_los_square",
	"arena_los_wall",
	"arena_random",
	"arena_ties",
];
/// The share of player routes that may differ in the files above (measured: 5 of 360 random routes).
const PLAYER_TIE_SHARE: f64 = 0.03;

fn golden_rows(stem: &str) -> Option<Vec<Value>> {
	let folder = repo_root().join(".local/golden/zombies");
	let mut runs: Vec<PathBuf> = std::fs::read_dir(folder)
		.ok()?
		.filter_map(Result::ok)
		.map(|entry| entry.path())
		.filter(|path| {
			let name = path
				.file_name()
				.and_then(|n| n.to_str())
				.unwrap_or_default();
			name.starts_with(&format!("NAV2_{stem}-"))
		})
		.collect();
	runs.sort();
	let text = std::fs::read_to_string(runs.last()?.join("lines.jsonl")).ok()?;
	Some(
		text.lines()
			.filter_map(|line| serde_json::from_str::<Value>(line).ok())
			.filter(|row| row["kind"] == "query")
			.collect(),
	)
}

fn case_lines(stem: &str) -> Option<Vec<Value>> {
	let path = repo_root().join(format!("tests/sim/cases/navigation/{stem}.jsonl"));
	let text = std::fs::read_to_string(path).ok()?;
	Some(
		text.lines()
			.filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
			.filter_map(|line| serde_json::from_str(line).ok())
			.collect(),
	)
}

/// How many of the oracle's rows of the case file the finder reproduces, of how many, for each kind of walker.
fn agreement(stem: &str) -> Option<[(usize, usize); 2]> {
	let (cases, rows) = (case_lines(stem)?, golden_rows(stem)?);
	let mut finder = PathFinder::default();
	let mut route = Route::default();
	let mut counts = [(0, 0); 2];
	for row in &rows {
		let case = cases.iter().find(|case| case["id"] == row["id"])?;
		let Ok(squares) = scenario::build(case, &scenario::Poses::new()) else {
			continue;
		};
		let step = &case["steps"][row["qi"].as_u64()? as usize - 1];
		let at = |key: &str| {
			(
				step[key][0].as_i64().unwrap_or(0) as i32,
				step[key][1].as_i64().unwrap_or(0) as i32,
			)
		};
		let actor = if step["actor"] == "player" {
			Actor::Player
		} else {
			Actor::Zombie
		};
		let request = PathRequest {
			actor,
			start: SquarePos::new(at("from").0, at("from").1, 0),
			goal: SquarePos::new(at("to").0, at("to").1, 0),
		};
		let status = finder.find_into(squares.view.as_ref(), &request, &mut route);
		let oracle_found = row["result"] == "HasPath";
		let same = (status == PathStatus::Found) == oracle_found
			&& Some(lone_request_delay(status, actor)) == row["ticks"].as_u64()
			&& (!oracle_found || (route.length - row["len"].as_f64()?).abs() <= LENGTH_TOLERANCE);
		let slot = &mut counts[usize::from(actor == Actor::Player)];
		slot.0 += usize::from(same);
		slot.1 += 1;
	}
	Some(counts)
}

#[test]
fn the_rules_reproduce_the_oracles_routes_exactly_in_the_exact_files() {
	for stem in EXACT_FILES {
		let Some(counts) = agreement(stem) else {
			eprintln!(
				"skipped {stem}: no golden or no generated case file (python3 tools/regen_tables.py)"
			);
			continue;
		};
		for (kind, (same, all)) in ["zombie", "player"].into_iter().zip(counts) {
			assert_eq!(same, all, "{stem}: {kind} routes that agree");
		}
	}
}

#[test]
fn the_zombies_routes_are_exact_and_the_players_differ_only_in_a_few_ties() {
	for stem in ZOMBIE_EXACT_FILES {
		let Some([(zombie_same, zombie_all), (player_same, player_all)]) = agreement(stem) else {
			eprintln!(
				"skipped {stem}: no golden or no generated case file (python3 tools/regen_tables.py)"
			);
			continue;
		};
		assert_eq!(zombie_same, zombie_all, "{stem}: zombie routes that agree");
		let allowed = (PLAYER_TIE_SHARE * player_all as f64) as usize;
		assert!(
			player_all - player_same <= allowed,
			"{stem}: {player_same} of {player_all} player routes agree"
		);
	}
}
