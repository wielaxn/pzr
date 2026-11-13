//! The bone log (`--bone-log DIR`) and the bone dump of a script (`--bone-dump DIR`): the files' shape, the update numbers shared with the
//! position log, and the matrices' own consistency (a bone's model matrix is its local matrix times its parent's model matrix). Needs the
//! local install; says so and passes without.

use std::path::{Path, PathBuf};

use pz_client::args::Args;
use pz_client::logic::input_script::InputScript;
use pz_client::play::script_run::run_script;
use pz_core::local_config::oracle_install;
use serde_json::Value;

const SETTLE: u64 = 20;
const UPDATES: u64 = 60;
const AIM_SCRIPT: &str = r#"{"kind":"scenario","name":"bones_t","start":[10690.5,9377.5,0],"facing":[0.7071,0.7071],"settle":20,"updates":60,"shots":[5,40]}
{"u":-10,"mouse":[300,0],"button":"none"}
{"u":0,"mouse":[300,0],"button":"right"}
{"u":10,"keys":"A"}
{"u":40,"keys":""}
"#;

fn scratch(name: &str) -> PathBuf {
	let dir = std::env::temp_dir().join(format!("pzr-bone-log-{name}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&dir);
	std::fs::create_dir_all(&dir).expect("a scratch folder");
	dir
}

fn lines_of(path: &Path) -> Vec<Value> {
	std::fs::read_to_string(path)
		.expect("the file")
		.lines()
		.map(|line| serde_json::from_str(line).expect("JSON"))
		.collect()
}

/// `a * b` of two 4 by 4 matrices in rows (the translation in the last column: a bone's model matrix is its parent's times its local).
fn product(
	a: &[f64],
	b: &[f64],
) -> Vec<f64> {
	let mut out = vec![0.0; 16];
	for row in 0..4 {
		for column in 0..4 {
			out[row * 4 + column] = (0..4).map(|k| a[row * 4 + k] * b[k * 4 + column]).sum();
		}
	}
	out
}

fn numbers(value: &Value) -> Vec<f64> {
	value.as_array().expect("an array").iter().map(|n| n.as_f64().expect("a number")).collect()
}

fn run_with(
	words: &[&str],
	script: &str,
) -> bool {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return false;
	}
	let mut arguments: Vec<String> =
		["pz-client", "pzr"].iter().chain(words).map(|word| (*word).to_owned()).collect();
	arguments.extend(["--profile".to_owned(), "faithful".to_owned()]);
	let run = Args::try_parse_from(arguments).expect("arguments").into_run().expect("a run");
	let script = InputScript::parse(script).expect("the script");
	assert_eq!(run_script(&run, &script).expect("the script runs"), SETTLE + UPDATES);
	true
}

/// The live log: a header with the bones, one line for each update the thinning keeps, numbered as the position log's rows.
#[test]
fn the_bone_log_has_a_line_for_each_update_numbered_as_the_position_log() {
	let dir = scratch("log");
	let positions = dir.join("positions.jsonl");
	let bones = dir.join("bones");
	let words = [
		"play",
		"--position-log",
		positions.to_str().expect("a path"),
		"--bone-log",
		bones.to_str().expect("a path"),
		"--bone-every",
		"2",
	];
	if !run_with(&words, AIM_SCRIPT) {
		return;
	}
	let log = lines_of(&bones.join("bones.jsonl"));
	assert_eq!(log[0]["kind"], "header");
	let bone_names: Vec<&str> = log[0]["bones"]
		.as_array()
		.expect("bones")
		.iter()
		.map(|b| b["name"].as_str().unwrap())
		.collect();
	assert!(bone_names.len() >= 35, "{} bones", bone_names.len());
	for wanted in ["Bip01_Spine1", "Bip01_L_UpperArm", "Bip01_R_Hand"] {
		assert!(bone_names.contains(&wanted), "{wanted}");
	}
	let records = &log[1..];
	let numbers_of_log: Vec<u64> = records.iter().map(|r| r["n"].as_u64().expect("n")).collect();
	assert_eq!(
		numbers_of_log,
		(0..(SETTLE + UPDATES) / 2).map(|i| 1 + 2 * i).collect::<Vec<u64>>()
	);
	let position_numbers: Vec<u64> = lines_of(&positions)
		.iter()
		.filter(|line| line["kind"] == "update")
		.map(|line| line["n"].as_u64().expect("n"))
		.collect();
	assert!(numbers_of_log.iter().all(|n| position_numbers.contains(n)), "same numbering");
	let last = records.last().expect("records");
	assert_eq!(last["local"].as_array().unwrap().len(), bone_names.len());
	assert_eq!(last["model"].as_array().unwrap().len(), bone_names.len());
	assert!(!last["tracks"].as_array().unwrap().is_empty(), "a mixed track at least");
	assert!(
		last["tracks"][0].get("loc").is_none(),
		"the live log leaves out the tracks' own matrices"
	);
	assert_model_is_local_times_parent(&log[0], last);
	assert_eq!(last["player"]["aiming"], true, "the script aims");
	let _ = std::fs::remove_dir_all(&dir);
}

fn assert_model_is_local_times_parent(
	header: &Value,
	record: &Value,
) {
	for (bone, spec) in header["bones"].as_array().unwrap().iter().enumerate() {
		let local = numbers(&record["local"][bone]);
		let model = numbers(&record["model"][bone]);
		assert_eq!(model.len(), 16);
		let expected = match spec["parent"].as_i64().unwrap() {
			-1 => local,
			parent => product(&numbers(&record["model"][parent as usize]), &local),
		};
		for (got, want) in model.iter().zip(&expected) {
			assert!((got - want).abs() < 2e-4, "bone {bone}: {got} against {want}");
		}
	}
}

/// The dump of a script: one file for each of the head's `shots`, named after the script and the update counted after the settle, in the
/// shape of the stock agent's dumps, with the tracks' own matrices.
#[test]
fn the_bone_dump_writes_a_stock_shaped_file_at_each_shot() {
	let dir = scratch("dump");
	let script_file = dir.join("bones_t.jsonl");
	std::fs::write(&script_file, AIM_SCRIPT).expect("the script file");
	let folder = dir.join("dumps");
	let words = [
		"script",
		script_file.to_str().expect("a path"),
		"--then-exit",
		"--bone-dump",
		folder.to_str().expect("a path"),
	];
	if !run_with(&words, AIM_SCRIPT) {
		return;
	}
	let mut names: Vec<String> = std::fs::read_dir(&folder)
		.expect("the folder")
		.map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
		.collect();
	names.sort();
	assert_eq!(names, ["bones_t_40.json", "bones_t_5.json"]);
	let dump: Value =
		serde_json::from_str(&std::fs::read_to_string(folder.join("bones_t_5.json")).unwrap())
			.unwrap();
	assert_eq!(dump["update"], SETTLE + 1 + 5);
	let bones = dump["bones"].as_array().expect("bones");
	assert!(bones.len() >= 35);
	for key in ["i", "name", "parent", "model", "local"] {
		assert!(bones[3].get(key).is_some(), "{key}");
	}
	for key in
		["angle", "shoulderTwistAngle", "shoulderTwistWeight", "characterAllowsTwist", "aiming"]
	{
		assert!(dump["player"].get(key).is_some(), "{key}");
	}
	let tracks = dump["tracks"].as_array().expect("tracks");
	assert!(tracks.len() >= 2, "the root layer's clip and the aiming layer's");
	for track in tracks {
		assert_eq!(track["bw"].as_array().unwrap().len(), bones.len());
		assert_eq!(track["loc"].as_array().unwrap().len(), bones.len());
	}
	let _ = std::fs::remove_dir_all(&dir);
}
