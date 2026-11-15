//! The flag log (`--flag-log DIR`): the file's shape, the updates of the settle left out, the flags' staircase of a turn (a change only every 4th update
//! at 60 a second) and the look that the polygon is cast along. Needs the local install; says so and passes without.

use std::path::PathBuf;

use pz_client::args::Args;
use pz_client::logic::input_script::InputScript;
use pz_client::play::script_run::run_script;
use pz_core::local_config::oracle_install;
use serde_json::Value;

const SETTLE: u64 = 150;
const UPDATES: u64 = 80;
const BOX: [i32; 4] = [10779, 9086, 10805, 9106];
const TURN_AT: u64 = 40;
const SETTLING_UPDATES: usize = 10;
/// A turn of the aim: the pointer east at the start, south at update 40.
const AIM_TURN: &str = r#"{"kind":"scenario","name":"flags_t","start":[10792.5,9096.5,0],"facing":[0.7071,-0.7071],"settle":150,"updates":80,"box":[10779,9086,10805,9106]}
{"u":-130,"mouse":[250,0],"button":"right"}
{"u":40,"mouse":[0,125]}
"#;

fn scratch() -> PathBuf {
	let dir = std::env::temp_dir().join(format!("pzr-flag-log-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&dir);
	std::fs::create_dir_all(&dir).expect("a scratch folder");
	dir
}

fn rows_of(dir: &std::path::Path) -> Vec<Value> {
	std::fs::read_to_string(dir.join("flags_t.jsonl"))
		.expect("the flag log")
		.lines()
		.map(|line| serde_json::from_str(line).expect("JSON"))
		.collect()
}

fn run_the_turn(dir: &std::path::Path) -> bool {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return false;
	}
	// the request is read from the script's file
	let file = dir.join("flags_t_script.jsonl");
	std::fs::write(&file, AIM_TURN).expect("the script file");
	let words = [
		"pz-client",
		"pzr",
		"--profile",
		"faithful",
		"--flag-log",
		dir.to_str().expect("a path"),
		"script",
		file.to_str().expect("a path"),
	];
	let run = Args::try_parse_from(words.map(str::to_owned))
		.expect("arguments")
		.into_run()
		.expect("a run");
	let script = InputScript::parse(AIM_TURN).expect("the script");
	assert_eq!(run_script(&run, &script).expect("the script runs"), SETTLE + UPDATES);
	true
}

fn can_see_text(row: &Value) -> String {
	let text = row["box"].as_str().expect("the box");
	text.as_bytes().chunks(5).map(|square| char::from(square[0])).collect()
}

#[test]
fn the_flag_log_has_a_row_for_each_update_after_the_settle_and_the_flags_change_every_4th_update() {
	let dir = scratch();
	if !run_the_turn(&dir) {
		return;
	}
	let rows = rows_of(&dir);
	assert_eq!(rows[0]["kind"], "vsh");
	assert_eq!(rows[0]["box"], serde_json::json!([BOX[0], BOX[1], BOX[2], BOX[3], 0]));
	assert_eq!(rows.last().expect("an end row")["kind"], "vse");
	let updates: Vec<&Value> = rows.iter().filter(|row| row["kind"] == "vs").collect();
	assert_eq!(updates.len() as u64, UPDATES);
	let numbers: Vec<u64> = updates.iter().map(|row| row["su"].as_u64().expect("su")).collect();
	assert_eq!(numbers, (0..UPDATES).collect::<Vec<u64>>());
	let squares = (BOX[2] - BOX[0] + 1) * (BOX[3] - BOX[1] + 1);
	assert_eq!(updates[0]["box"].as_str().expect("box").len() as i32, 5 * squares);
	let flags: Vec<String> = updates.iter().map(|row| can_see_text(row)).collect();
	// the cone's last degrees of settling after the 150 updates of the settle move a border square once, near the start (the stock's cone has settled
	// for far longer before its scripts start)
	let changes: Vec<usize> =
		(SETTLING_UPDATES..flags.len()).filter(|u| flags[*u] != flags[*u - 1]).collect();
	assert!(!changes.is_empty(), "a 90 degree turn changes the flags");
	for pair in changes.windows(2) {
		assert_eq!((pair[1] - pair[0]) % 4, 0, "the flags change only at a renewal: {changes:?}");
	}
	let first = changes[0] as u64;
	assert!((TURN_AT + 4..=TURN_AT + 9).contains(&first), "the first change at {first}");
}

#[test]
fn the_look_of_the_log_turns_at_the_animations_pace_and_not_in_one_update() {
	let dir = scratch();
	if !run_the_turn(&dir) {
		return;
	}
	let rows = rows_of(&dir);
	let looks: Vec<f64> = rows
		.iter()
		.filter(|row| row["kind"] == "vs")
		.map(|row| row["ly"].as_f64().unwrap().atan2(row["lx"].as_f64().unwrap()).to_degrees())
		.collect();
	let mut largest: f64 = 0.0;
	for u in TURN_AT as usize..(TURN_AT as usize + 30) {
		let step = (looks[u + 1] - looks[u] + 540.0) % 360.0 - 180.0;
		largest = largest.max(step.abs());
	}
	assert!((1.0..=11.0).contains(&largest), "the look turns at most {largest} degrees an update");
}
