//! Parity probe of the zombie rules: runs the Rust zombies on the scenes of the oracle's trials and writes what they do, in the
//! shapes the research checkers read (`tools/parity/zombie_senses/compare.py`).
//!
//! ```text
//! zombie_probe --scenarios FILE [--out FILE]
//! ```
//!
//! `FILE` has one JSON line per scene, written by the compare script from the golden runs and the spec's tables:
//!
//! - `react`: the zombies of a sound trial (their places relative to the sound's square, the hearing option, the sound), run for 21 s
//!   with the state sampled every 0.05 s, as the oracle logged them (noise-hearing N5 to N8).
//! - `attract`: the rows of the sound manager's values (zombie and sound places, radius, volume, the zombie's hearing factor).
//! - `sight`: one cell of the sight table: many zombies at a distance from a standing player, facing away by an angle.
//! - `busy`: zombies with a target and a loud sound on the other side (noise-hearing N9).
//! - `speed`: zombies of every speed kind walking toward a far player (client-rates Z1).
//! - `follow`: one scene of how a zombie follows a route (navigation N16 to N22).
//!
//! The scenes are the hand-built arena of `examples/shared/zombie_scenes.rs`, the same code as the tests.

mod attract;
mod busy;
mod follow;
mod react;
#[path = "../shared/zombie_scenes.rs"]
mod scenes;
mod sight;
mod speed;

use std::path::PathBuf;
use std::process::ExitCode;

use pz_probe_kit::{config, dump, files};
use serde_json::Value;

const DEFAULT_SCENARIOS: &str = ".local/engine/zombie_senses/scenarios.jsonl";
const DEFAULT_OUTPUT: &str = ".local/engine/zombie_senses/rows.jsonl";

fn main() -> ExitCode {
	let args: Vec<String> = std::env::args().skip(1).collect();
	match run(&args) {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("zombie_probe: {message}");
			ExitCode::from(2)
		}
	}
}

fn run(args: &[String]) -> Result<(), String> {
	let (scenarios, out) = parse_options(args)?;
	let scenes = files::read_json_lines(&scenarios).ok_or(format!(
		"cannot read {}: run the compare script first",
		scenarios.display()
	))?;
	let rows: Vec<String> = scenes.iter().map(answer).collect::<Result<_, _>>()?;
	dump::write_lines(&out, rows.iter().map(String::as_str))?;
	println!(
		"zombie_probe: {} scenes answered, written to {}",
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

fn answer(scene: &Value) -> Result<String, String> {
	let kind = scene["kind"].as_str().ok_or("a scene has no kind")?;
	let row = match kind {
		"react" => react::run(scene)?,
		"attract" => attract::run(scene)?,
		"sight" => sight::run(scene)?,
		"busy" => busy::run(scene)?,
		"speed" => speed::run(scene)?,
		"follow" => follow::run(scene)?,
		other => return Err(format!("unknown scene kind {other}")),
	};
	serde_json::to_string(&row).map_err(|e| e.to_string())
}
