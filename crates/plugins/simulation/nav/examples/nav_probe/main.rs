//! Parity probe of `pz-nav`: the routes of the navigation case files, written in the oracle's golden format so that
//! `tests/oracle/sim/check_paths.py` can read them.
//!
//! ```text
//! nav_probe [--out DIR] [STEM...]
//! ```
//!
//! For every case file `tests/sim/cases/navigation/<STEM>.jsonl` (all of them the checker reads, when none is named) the arena of
//! each case is built from its fields with a small arena (no map), each `path` step is asked of the path finder, and the answers are
//! written to `DIR/NAV2_<STEM>-rust/lines.jsonl` (and `DIR/NAV_<name>-rust` for the four first-pass files) as one JSON line per
//! request: result, updates until the answer, route length and corner points. The routes that need the real map (the stairs) are
//! not written; the harness compare script reports those sections as skipped. Standard timing is not measured here
//! (`cargo test -p pz-nav --release -- --ignored timing` prints it).

#[path = "../shared/case_rows.rs"]
mod case_rows;
mod scenario;

use std::path::PathBuf;
use std::process::ExitCode;

use pz_nav::{PathFinder, Route, lone_request_delay};
use pz_probe_kit::ordered::Json;
use pz_probe_kit::sim_cases::case_lines;
use pz_probe_kit::{config, dump, files};
use scenario::{CaseSquares, Unbuildable};
use serde_json::Value;

const DEFAULT_OUTPUT: &str = ".local/engine/nav_paths";
/// The case files the checker reads, in its order.
const STEMS: [&str; 25] = [
	"arena_open",
	"arena_walls",
	"arena_blocks",
	"arena_rooms",
	"arena_los_square",
	"arena_los_wall",
	"arena_los_tight",
	"arena_corner",
	"arena_corner_solid",
	"arena_random",
	"arena_lines",
	"arena_openings",
	"arena_loops",
	"arena_hairpin",
	"arena_farroom",
	"arena_spiral",
	"arena_characters",
	"arena_failures",
	"arena_ties",
	"arena_diag_pieces",
	"arena_vehicles",
	"arena_vehicle_hulls",
	"map_openings",
	"map_levels",
	"map_distance",
];
/// The first-pass files whose goldens carry the older name `NAV_<word>`.
const FIRST_PASS: [(&str, &str); 4] = [
	("arena_open", "NAV_open"),
	("arena_walls", "NAV_walls"),
	("arena_blocks", "NAV_blocks"),
	("arena_rooms", "NAV_rooms"),
];
const RUN_SUFFIX: &str = "rust";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("nav_probe: {message}");
			ExitCode::from(2)
		}
	}
}

fn run(args: &[String]) -> Result<(), String> {
	let (out, stems) = parse_options(args)?;
	let mut finder = PathFinder::default();
	let mut skipped = 0;
	for stem in &stems {
		let lines = case_lines("navigation", stem);
		let poses = golden_vehicle_poses(stem);
		let (mut rows, unbuilt) = rows_of_file(&mut finder, &lines, &poses)?;
		rows.splice(1..1, poses_as_lines(&poses));
		skipped += unbuilt;
		if unbuilt == lines.len() {
			println!("{stem}: not built (needs the real map)");
			continue;
		}
		write_golden_style(&out, stem, &rows)?;
		println!("{stem}: {} requests answered", rows.len() - 1);
	}
	println!("nav_probe: {skipped} case lines need the real map");
	Ok(())
}

fn parse_options(args: &[String]) -> Result<(PathBuf, Vec<String>), String> {
	let mut out = config::repo_root().join(DEFAULT_OUTPUT);
	let mut stems = Vec::new();
	let mut rest = args.iter();
	while let Some(argument) = rest.next() {
		if argument == "--out" {
			out = PathBuf::from(rest.next().ok_or("--out needs a folder")?);
		} else {
			stems.push(argument.clone());
		}
	}
	if stems.is_empty() {
		stems = STEMS.iter().map(|stem| (*stem).to_owned()).collect();
	}
	Ok((out, stems))
}

/// The rows of one case file, and how many of its case lines could not be built.
fn rows_of_file(
	finder: &mut PathFinder,
	lines: &[String],
	poses: &scenario::Poses,
) -> Result<(Vec<String>, usize), String> {
	let mut rows = vec![Json::object([("kind", Json::text("arena"))]).line()];
	let mut route = Route::default();
	let mut unbuilt = 0;
	for line in lines {
		let case: Value = serde_json::from_str(line).map_err(|e| format!("bad case line: {e}"))?;
		let squares = match scenario::build(&case, poses) {
			Ok(squares) => squares,
			Err(Unbuildable::NeedsRealMap) => {
				unbuilt += 1;
				continue;
			}
			Err(Unbuildable::Malformed(why)) => return Err(format!("{}: {why}", case["id"])),
		};
		answer_case(finder, &case, &squares, &mut route, &mut rows)?;
	}
	Ok((rows, unbuilt))
}

fn answer_case(
	finder: &mut PathFinder,
	case: &Value,
	squares: &CaseSquares,
	route: &mut Route,
	rows: &mut Vec<String>,
) -> Result<(), String> {
	let steps = case["steps"].as_array().ok_or("a case without steps")?;
	for (index, step) in steps.iter().enumerate() {
		let request = case_rows::request_of(step, squares.origin)?;
		let status = finder.find_into(squares.view.as_ref(), &request, route);
		let ticks = lone_request_delay(status, request.actor);
		rows.push(case_rows::row(case, index + 1, step, request.actor, status, ticks, route));
	}
	Ok(())
}

/// The poses the oracle's debug spawn gave the vehicles of a case file (its `vehicle` lines; the pose is part of the setup the oracle
/// measured, the engine cannot choose it). Empty when the case file has none or the golden is missing.
fn golden_vehicle_poses(stem: &str) -> scenario::Poses {
	let folder = config::repo_root().join(".local/golden/zombies");
	let prefix = format!("NAV2_{stem}-");
	let mut runs: Vec<PathBuf> = std::fs::read_dir(folder)
		.into_iter()
		.flatten()
		.filter_map(Result::ok)
		.map(|entry| entry.path())
		.filter(|path| {
			let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
			name.starts_with(&prefix) && !name.ends_with(RUN_SUFFIX)
		})
		.collect();
	runs.sort();
	let Some(rows) = runs.last().and_then(|run| files::read_json_lines(&run.join("lines.jsonl")))
	else {
		return scenario::Poses::new();
	};
	rows.into_iter()
		.filter(|row| row["kind"] == "vehicle")
		.filter_map(|row| Some((row["id"].as_str()?.to_owned(), row)))
		.collect()
}

/// The pose lines, in the order of their case ids, to put in the engine's rows (the checker reads the poses from them).
fn poses_as_lines(poses: &scenario::Poses) -> Vec<String> {
	let mut ids: Vec<&String> = poses.keys().collect();
	ids.sort();
	ids.into_iter().map(|id| poses[id].to_string()).collect()
}

/// Writes the rows where the checker looks for a golden run: `NAV2_<stem>-rust/lines.jsonl`, and the first-pass name too.
fn write_golden_style(
	out: &std::path::Path,
	stem: &str,
	rows: &[String],
) -> Result<(), String> {
	let mut names = vec![format!("NAV2_{stem}-{RUN_SUFFIX}")];
	if let Some((_, old)) = FIRST_PASS.iter().find(|(file, _)| *file == stem) {
		names.push(format!("{old}-{RUN_SUFFIX}"));
	}
	for name in names {
		dump::write_lines(&out.join(&name).join("lines.jsonl"), rows.iter().map(String::as_str))?;
	}
	Ok(())
}
