//! The key script replay (`--input-script`): a script plays without a window, the position log holds one line for each update with the
//! script's keys, the player goes the way the keys say, and two runs of the same script write the same places. Needs the local install;
//! says so and passes without.

use clap::Parser;
use pz_client::args::Args;
use pz_client::logic::input_script::InputScript;
use pz_client::play::script_run::run_script;
use pz_core::local_config::oracle_install;
use serde_json::Value;

const SCRIPT: &str = r#"{"kind":"scenario","name":"t","start":[10690.5,9377.5,0],"settle":20,"updates":180}
{"u":0,"keys":"RD"}
{"u":60,"keys":"RA"}
{"u":180,"keys":""}
"#;

/// Plays the script and returns the update lines of the log it wrote.
fn play(log: &std::path::Path) -> Option<Vec<Value>> {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return None;
	}
	let words = ["pz-client", "--single-player", "--profile", "faithful", "--position-log"];
	let mut arguments: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
	arguments.push(log.display().to_string());
	let run = Args::try_parse_from(arguments).expect("arguments").into_run().expect("a run");
	let script = InputScript::parse(SCRIPT).expect("the script");
	assert_eq!(run_script(&run, &script).expect("the script runs"), 200);
	let text = std::fs::read_to_string(log).expect("the log");
	Some(
		text.lines()
			.map(|line| serde_json::from_str::<Value>(line).expect("JSON"))
			.filter(|line| line["kind"] == "update")
			.collect(),
	)
}

#[test]
fn a_script_plays_headless_and_the_log_follows_its_keys() {
	let dir = std::env::temp_dir().join(format!("pzr-input-script-{}", std::process::id()));
	std::fs::create_dir_all(&dir).expect("a folder");
	let Some(updates) = play(&dir.join("a.jsonl")) else {
		return;
	};
	assert_eq!(updates.len(), 200, "settle and script, one line each");
	assert_eq!(updates[20]["keys"], "DR", "update 0 of the script is the 21st of the run");
	assert_eq!(updates[85]["keys"], "AR");
	let east = |index: usize| updates[index]["pos"][0].as_f64().expect("x");
	assert!(east(79) > east(20), "D goes north-east: east grows");
	assert!(east(199) < east(79) - 1.0, "then A goes back south-west");
	let second = play(&dir.join("b.jsonl")).expect("the install is there");
	for (a, b) in updates.iter().zip(&second) {
		assert_eq!(a["pos"], b["pos"], "the same script is the same run");
	}
	let _ = std::fs::remove_dir_all(&dir);
}
