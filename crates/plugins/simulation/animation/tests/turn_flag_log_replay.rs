//! The turn-around flag rule (animation-state AS25) over the logged direction, body angle and `isTurning` of every row of the stock's circle
//! runs (`.local/golden/player_motion/circle-a`, `circle-b`): the flag of every row after the first rise agrees (37,650 rows), cancels
//! and one-update gaps included. Skipped when the golden is missing.

use pz_animation::logic::turn_flags::{TurnAround, TurnAroundChange, closest_degrees};
use pz_core::local_config::repo_root;
use serde_json::Value;

/// The rows of the stock's circle runs that the flag rule is checked on (AS25: all 126 runs).
const CHECKED_ROWS: usize = 37_650;

/// The cancel rows of the runs without a frame-time hitch (AS25: 149, 122 of them a one-update gap).
const HITCH_FREE_CANCELS: usize = 149;

struct Row {
	direction: f32,
	body: f32,
	turning: bool,
	flag: bool,
}

fn read(line: &Value) -> Option<Row> {
	let vars = line["anim"]["debug_vars"].as_object()?;
	let number = |name: &str| vars.get(name)?.as_str()?.parse::<f64>().ok().map(|v| v as f32);
	let flag = |name: &str| vars.get(name).and_then(Value::as_str).map(|text| text == "true");
	Some(Row {
		direction: number("angle")?,
		body: number("animangle")?,
		turning: flag("isturning")?,
		flag: flag("isturningaround")?,
	})
}

fn runs() -> Vec<(Vec<Value>, bool)> {
	let mut runs = Vec::new();
	for folder in ["circle-a", "circle-b"] {
		let Ok(entries) =
			std::fs::read_dir(repo_root().join(format!(".local/golden/player_motion/{folder}")))
		else {
			continue;
		};
		let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
		paths.sort();
		for path in paths.iter().filter(|path| path.extension().is_some_and(|e| e == "jsonl")) {
			let Ok(text) = std::fs::read_to_string(path) else {
				continue;
			};
			let lines: Vec<Value> =
				text.lines().filter_map(|line| serde_json::from_str(line).ok()).collect();
			let clean = lines
				.iter()
				.find(|line| line["kind"] == "end")
				.is_some_and(|end| end["hitches"].as_u64().unwrap_or(0) == 0);
			runs.push((lines.into_iter().filter(|line| line["kind"] == "update").collect(), clean));
		}
	}
	runs
}

/// What the rule says about every row of one run after the first rise: `(rows, rows that agree with the log, cancel rows)`.
fn check_run(rows: &[Value]) -> (usize, usize, usize) {
	let parsed: Vec<Option<Row>> = rows.iter().map(read).collect();
	let mut state: Option<TurnAround> = None;
	let (mut seen, mut agree, mut cancels) = (0, 0, 0);
	for index in 1..parsed.len() {
		let (Some(row), Some(before)) = (&parsed[index], &parsed[index - 1]) else {
			continue;
		};
		let twist = closest_degrees(before.body, row.direction);
		let was = state.map_or(before.flag, |state| state.up);
		let known = state.unwrap_or(TurnAround {
			up: was,
			start_direction: row.direction,
		});
		// Until the first rise the start direction is unknown: a flag that is up follows the wish alone.
		let (now, change) = if state.is_none() && was {
			let up = row.turning
				&& twist.abs() > pz_animation::logic::turn_flags::TURN_AROUND_KEEPS_OVER_DEGREES;
			(
				TurnAround {
					up,
					..known
				},
				TurnAroundChange::None,
			)
		} else {
			known.next(row.turning, twist, row.direction)
		};
		if state.is_some() || now.up {
			state = Some(now);
		}
		if state.is_some() {
			seen += 1;
			agree += usize::from(now.up == row.flag);
			cancels += usize::from(change == TurnAroundChange::TargetChanged);
		}
	}
	(seen, agree, cancels)
}

#[test]
fn the_flag_rule_rebuilds_the_logged_flag_of_every_row() {
	let runs = runs();
	if runs.is_empty() {
		return;
	}
	let (mut seen, mut agree, mut clean_cancels) = (0, 0, 0);
	for (rows, clean) in &runs {
		let (run_seen, run_agree, run_cancels) = check_run(rows);
		seen += run_seen;
		agree += run_agree;
		if *clean {
			clean_cancels += run_cancels;
		}
	}
	eprintln!("{agree} of {seen} rows agree, {clean_cancels} cancels in the hitch-free runs");
	assert_eq!(seen, CHECKED_ROWS);
	assert_eq!(agree, seen);
	assert_eq!(clean_cancels, HITCH_FREE_CANCELS);
}
