//! The key script replay (`pzr script`): a script plays without a window, the position log holds one line for each update with the
//! script's keys, the player goes the way the keys say, and two runs of the same script write the same places. Needs the local install;
//! says so and passes without.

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
	let words = ["pz-client", "pzr", "play", "--profile", "faithful", "--position-log"];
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

/// The command `pzr script` on the real binary: no window, a log of one line for each update, a successful exit.
#[test]
fn the_script_command_plays_a_script_on_the_real_binary_without_a_window() {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return;
	}
	let dir = std::env::temp_dir().join(format!("pzr-script-command-{}", std::process::id()));
	std::fs::create_dir_all(&dir).expect("a folder");
	let (script, log) = (dir.join("keys.jsonl"), dir.join("log.jsonl"));
	std::fs::write(&script, SCRIPT).expect("the script");
	let output = std::process::Command::new(env!("CARGO_BIN_EXE_pz-client"))
		.args(["-nosound", "pzr", "--profile", "faithful", "--position-log"])
		.arg(&log)
		.arg("script")
		.arg(&script)
		.arg("--then-exit")
		.env("PZR_AUDIO", "nosound")
		.output()
		.expect("the client starts");
	assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
	let text = std::fs::read_to_string(&log).expect("the log");
	let updates = text.lines().filter(|line| line.contains("\"kind\":\"update\"")).count();
	assert_eq!(updates, 200, "settle and script, one line each");
	let _ = std::fs::remove_dir_all(&dir);
}

/// The head's `facing` is where the character stands from the first update of the settle: the log's facing is its angle, the body is the
/// same direction wrapped into minus pi up to but not including pi (west is minus pi), and no turn is under way when the keys come.
#[test]
fn the_head_facing_is_where_the_character_stands_from_the_first_update() {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return;
	}
	let dir = std::env::temp_dir().join(format!("pzr-script-facing-{}", std::process::id()));
	std::fs::create_dir_all(&dir).expect("a folder");
	let cases = [
		("[0,1]", std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2),
		("[-1,0]", std::f64::consts::PI, -std::f64::consts::PI),
		("[0,-1]", -std::f64::consts::FRAC_PI_2, -std::f64::consts::FRAC_PI_2),
		("[1,0]", 0.0, 0.0),
	];
	for (index, (vector, facing, body)) in cases.into_iter().enumerate() {
		let text = format!(
			"{{\"kind\":\"scenario\",\"name\":\"t\",\"start\":[10690.5,9377.5,0],\"facing\":{vector},\"settle\":10,\"updates\":30}}\n{{\"u\":0,\"keys\":\"W\"}}\n"
		);
		let log = dir.join(format!("{index}.jsonl"));
		let words =
			["pz-client", "-nosound", "pzr", "play", "--profile", "faithful", "--position-log"];
		let mut arguments: Vec<String> = words.iter().map(|word| (*word).to_owned()).collect();
		arguments.push(log.display().to_string());
		let run = Args::try_parse_from(arguments).expect("arguments").into_run().expect("a run");
		let script = InputScript::parse(&text).expect("the script");
		run_script(&run, &script).expect("the script runs");
		let lines: Vec<Value> = std::fs::read_to_string(&log)
			.expect("the log")
			.lines()
			.filter_map(|line| serde_json::from_str::<Value>(line).ok())
			.filter(|line| line["kind"] == "update")
			.collect();
		let first = &lines[0];
		assert!(
			(first["facing"].as_f64().unwrap() - facing).abs() < 1e-6,
			"{vector}: facing {}",
			first["facing"]
		);
		assert!(
			(first["body"].as_f64().unwrap() - body).abs() < 1e-6,
			"{vector}: body {}",
			first["body"]
		);
		for line in &lines[..10] {
			assert_eq!(
				line["anim"]["vars"]["isTurning"], "false",
				"{vector}: no turn while the character stands"
			);
			assert_eq!(
				line["anim"]["vars"]["isTurningAround"], "false",
				"{vector}: no turn-around while the character stands"
			);
		}
	}
	let _ = std::fs::remove_dir_all(&dir);
}
