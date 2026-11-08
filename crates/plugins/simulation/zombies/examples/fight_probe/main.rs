//! Parity probe of the zombie fight: replays the scenes of the oracle's fight measurements through the Rust fight plugin and writes what
//! the engine does, in the rows the compare script reads (`tools/parity/zombie_fight/compare.py`, format `pzr-fight-rows/1`).
//!
//! ```text
//! fight_probe --scenarios FILE [--out FILE]
//! ```
//!
//! `FILE` has one JSON line per scene, written by `compare.py --prepare` from the golden summary:
//!
//! - `chase`: one zombie of a speed option at a distance from a standing player, made aware of it (zombie-behaviour F1).
//! - `lying`: many zombies of a speed option knocked down by a report (F2).
//! - `stagger`: one hit with a weapon and a Strength level (F3).
//! - `thump_damage`: thumps on a door, gate, window, barricade or wall piece by zombies of a strength (F4).
//! - `thump_rate`: reported thumps of a zombie kind on a door or window (F5).
//! - `eat`: one zombie beginning to eat a downed player at a distance (F8).
//! - `wound`: landed attacks on each body part of a bare victim (F6).
//!
//! The scenes are the hand-built arena of `examples/shared/zombie_scenes.rs`, the same code as the tests.

mod chase;
mod eat;
mod knockdown;
#[path = "../shared/zombie_scenes.rs"]
mod scenes;
mod stagger;
mod thump_damage;
mod thump_rate;
mod wound;

use std::path::PathBuf;
use std::process::ExitCode;

use pz_probe_kit::{config, dump, files};
use pz_zombies::{SpeedOption, ZombieLore};
use serde_json::{Value, json};

const DEFAULT_SCENARIOS: &str = ".local/engine/zombie_fight/scenarios.jsonl";
const DEFAULT_OUTPUT: &str = ".local/engine/zombie_fight/rows.jsonl";
const ROW_FORMAT: &str = "pzr-fight-rows/1";
/// The world seed of every scene.
const SEED: u64 = 4242;

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("fight_probe: {message}");
			ExitCode::from(2)
		}
	}
}

fn run(args: &[String]) -> Result<(), String> {
	let (scenarios, out) = parse_options(args)?;
	let scenes = files::read_json_lines(&scenarios)
		.ok_or(format!("cannot read {}: run the compare script first", scenarios.display()))?;
	let mut rows = Vec::new();
	for scene in &scenes {
		rows.extend(answer(scene)?);
	}
	let lines: Vec<String> = rows.iter().map(Value::to_string).collect();
	dump::write_lines(&out, lines.iter().map(String::as_str))?;
	println!(
		"fight_probe: {} scenes answered with {} rows, written to {}",
		scenes.len(),
		rows.len(),
		out.display()
	);
	Ok(())
}

fn parse_options(args: &[String]) -> Result<(PathBuf, PathBuf), String> {
	let mut scenarios = config::repo_root().join(DEFAULT_SCENARIOS);
	let mut out = config::repo_root().join(DEFAULT_OUTPUT);
	let mut rest = args.iter();
	while let Some(flag) = rest.next() {
		let value = rest.next().ok_or(format!("{flag} needs a value"))?;
		match flag.as_str() {
			"--scenarios" => scenarios = PathBuf::from(value),
			"--out" => out = PathBuf::from(value),
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok((scenarios, out))
}

fn answer(scene: &Value) -> Result<Vec<Value>, String> {
	let kind = scene["kind"].as_str().ok_or("a scene has no kind")?;
	match kind {
		"chase" => chase::run(scene),
		"lying" => knockdown::run(scene),
		"stagger" => stagger::run(scene),
		"thump_damage" => thump_damage::run(scene),
		"thump_rate" => thump_rate::run(scene),
		"eat" => eat::run(scene),
		"wound" => wound::run(scene),
		other => Err(format!("unknown scene kind {other}")),
	}
}

/// A row of the probe's output: the format and the case, then the fields.
fn row(
	case: &str,
	fields: Value,
) -> Value {
	let mut row = json!({"format": ROW_FORMAT, "case": case});
	if let (Some(row), Some(fields)) = (row.as_object_mut(), fields.as_object()) {
		row.extend(fields.clone());
	}
	row
}

/// The speed option of the game's setting: 1 sprinters, 2 fast shamblers, 3 shamblers.
fn speed_of(option: u64) -> Result<SpeedOption, String> {
	match option {
		1 => Ok(SpeedOption::Sprinters),
		2 => Ok(SpeedOption::FastShamblers),
		3 => Ok(SpeedOption::Shamblers),
		other => Err(format!("no speed option {other}")),
	}
}

fn lore_of(option: u64) -> Result<ZombieLore, String> {
	Ok(scenes::lore(speed_of(option)?, 2, 2))
}

fn number(
	scene: &Value,
	key: &str,
) -> Result<f64, String> {
	scene[key].as_f64().ok_or(format!("a scene has no number {key}"))
}

fn whole(
	scene: &Value,
	key: &str,
) -> Result<u64, String> {
	scene[key].as_u64().ok_or(format!("a scene has no whole number {key}"))
}
