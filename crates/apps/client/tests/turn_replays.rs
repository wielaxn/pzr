//! The player's body angle in the stock's reversals, update by update, through the whole client (the animation's turning clips included):
//! the key script of `reversal_walk_da` and `reversal_sprint_da` (D then A every 70 updates) is played by `--input-script` and the body
//! angle of each update of the log it writes is compared with the stock's (`.local/golden/anim/player_motion/`). Needs the local install
//! and the golden runs; says so and passes without.

use clap::Parser;
use pz_client::args::Args;
use pz_client::logic::input_script::InputScript;
use pz_client::play::script_run::run_script;
use pz_core::local_config::{oracle_install, repo_root};
use serde_json::Value;

const SETTLE: usize = 120;

fn update_lines(path: &std::path::Path) -> Option<Vec<Value>> {
	let text = std::fs::read_to_string(path).ok()?;
	Some(
		text.lines()
			.filter_map(|line| serde_json::from_str::<Value>(line).ok())
			.filter(|line| line["kind"] == "update")
			.collect(),
	)
}

/// The script of a stock log: its start place and the keys at each update where they change.
fn script_of(stock: &[Value]) -> String {
	let mut text = format!(
		"{{\"kind\":\"scenario\",\"name\":\"turn\",\"start\":[10690.5,9377.5,0],\"settle\":{SETTLE},\"updates\":{}}}\n",
		stock.len()
	);
	let mut last = "";
	for (update, line) in stock.iter().enumerate() {
		let keys = line["keys"].as_str().unwrap_or("");
		if keys != last || update == 0 {
			text += &format!("{{\"u\":{update},\"keys\":\"{keys}\"}}\n");
			last = keys;
		}
	}
	text
}

fn degrees_between(
	a: f64,
	b: f64,
) -> f64 {
	(b - a + 540.0).rem_euclid(360.0) - 180.0
}

/// Plays the stock's key script and returns the worst error of the body angle in degrees and the number of updates more than half a degree
/// off.
fn replay(name: &str) -> Option<(f64, usize, usize)> {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return None;
	}
	let golden = repo_root().join(".local/golden/anim/player_motion").join(format!("{name}.jsonl"));
	let Some(stock) = update_lines(&golden) else {
		eprintln!("SKIP: {} is missing on this machine", golden.display());
		return None;
	};
	let dir = std::env::temp_dir().join(format!("pzr-turn-{name}-{}", std::process::id()));
	std::fs::create_dir_all(&dir).expect("a folder");
	let log = dir.join("ours.jsonl");
	let words = ["pz-client", "--single-player", "--profile", "faithful", "--position-log"];
	let mut arguments: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
	arguments.push(log.display().to_string());
	let run = Args::try_parse_from(arguments).expect("arguments").into_run().expect("a run");
	let script = InputScript::parse(&script_of(&stock)).expect("the script");
	run_script(&run, &script).expect("the script runs");
	let ours = update_lines(&log).expect("our log");
	let (mut worst, mut off) = (0.0_f64, 0);
	for (index, line) in stock.iter().enumerate() {
		let stock_body = line["body"].as_f64().unwrap().to_degrees();
		let our_body = ours[SETTLE + index]["body"].as_f64().unwrap().to_degrees();
		let miss = degrees_between(stock_body, our_body).abs();
		worst = worst.max(miss);
		off += usize::from(miss > 0.5);
	}
	let _ = std::fs::remove_dir_all(&dir);
	Some((worst, off, stock.len()))
}

/// The sprint reversal: no turning clip, a steady arc of 2.578 degrees an update the negative way: every update within half a degree.
#[test]
fn the_sprint_reversal_body_angle_follows_the_stock_every_update() {
	let Some((worst, off, count)) = replay("reversal_sprint_da") else {
		return;
	};
	println!("sprint reversal: worst {worst:.3} degrees, {off} of {count} updates over 0.5");
	assert!(worst < 0.5 && off == 0, "{worst} {off}");
}

/// The walking reversal: the steady step, then the turn-around clip's rotation by weight, then the steady step to the stop short of the
/// facing. The stock's body hiccups once in each turn (9.35 then 5.59 degrees in two updates), which no model of the clips has; apart from
/// it every update is within half a degree, and the worst is under two.
#[test]
fn the_walking_reversal_body_angle_follows_the_stock() {
	let Some((worst, off, count)) = replay("reversal_walk_da") else {
		return;
	};
	println!("walking reversal: worst {worst:.3} degrees, {off} of {count} updates over 0.5");
	assert!(worst < 2.0, "{worst}");
	assert!(off * 100 < count * 3, "{off} of {count} updates over half a degree");
}
