//! The stock's face probe (`tests/oracle/motion/cone_face.lua`) read back: per case and per update the place, the look vector, the aim vector,
//! the can-see and could-see flags of the 19 by 19 squares round the player, and the animation player's angles from the java agent's trace
//! (body angle, wanted angle, twist angle, shoulder twist, maximum twist). The clock is the checker's (`cone_face_report.py`): a quantity "at n" is
//! what a Lua call reads at the start of update n, so the pose "at n" is the one the update n - 1 made.
//!
//! Local material only (`.local/motion`, `.local/oracle-hooks/out`): every reader answers `None` when the run is not on this machine.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;

use crate::config::repo_root;

/// The three runs of the probe: the motion run folder and the agent's output folder of each.
pub const RUNS: [(&str, &str); 3] = [
	("coneface-20261111T205415Z-144bbf", "face-a"),
	("conefaceb-20261111T210340Z-50370b", "face-b"),
	("conefacec-20261111T211202Z-9b6ab7", "face-c"),
];

/// Side of the block of squares the sampler logged round the player.
pub const SIDE: usize = 19;
/// The half of it.
pub const HALF_BLOCK: i32 = 9;
/// A pose that stays under this many nanoseconds is a half-made one: the agent read while the update was writing the matrices.
const MIN_DWELL_NANOSECONDS: i64 = 4_000_000;
/// The Lua look vector equals the pose's body angle plus twist within this many degrees (vision.md V37 a).
const LOOK_MATCH_DEGREES: f64 = 0.02;

/// The animation player's angles of one pose, in degrees, east 0 and south 90.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StockPose {
	pub body: f64,
	pub wanted: f64,
	pub twist: f64,
	pub shoulder_twist: f64,
	/// The angle from the body angle to the wanted angle, the short way round: what the twist follows.
	pub target_twist: f64,
	pub maximum_twist: f64,
	pub aiming: bool,
}

impl StockPose {
	/// The look angle: the body angle plus the twist angle (V37 a), in degrees.
	pub fn look(&self) -> f64 {
		self.body + self.twist
	}
}

/// What the probe logged at the start of one update.
#[derive(Debug, Clone)]
pub struct StockUpdate {
	pub place: (f64, f64),
	/// The square the player stood on, which the block of flags is centred on.
	pub block: (i32, i32),
	/// The Lua look vector as a world angle in degrees from 0 up to 360, when logged.
	pub look: Option<f64>,
	/// The Lua aim vector (the pointer's world direction while the aim input is held) as a world angle, when logged.
	pub aim: Option<f64>,
	/// Row-major flags, '1' for true, one character per square of the 19 by 19 block.
	pub see: String,
	pub could: String,
	pub pose: Option<StockPose>,
	/// The keyed forward direction (Lua) as a world angle in degrees, and whether the player was aiming, from the motion row of the update.
	pub forward: Option<f64>,
	pub aiming: bool,
}

/// One case of the script (a tag), its updates and the events its script logged.
#[derive(Debug, Clone, Default)]
pub struct StockCase {
	pub updates: BTreeMap<u64, StockUpdate>,
	pub events: Vec<(String, u64)>,
}

impl StockCase {
	/// The update of the first event of that name.
	pub fn event(&self, name: &str) -> Option<u64> {
		self.events
			.iter()
			.find(|(event, _)| event == name)
			.map(|(_, n)| *n)
	}

	/// The first update logged.
	pub fn first_update(&self) -> u64 {
		*self.updates.keys().next().expect("a case has updates")
	}
}

/// Every case of one run, by tag, in the order of the script.
pub type StockCases = BTreeMap<String, StockCase>;

fn wrap_degrees(angle: f64) -> f64 {
	(angle + 180.0).rem_euclid(360.0) - 180.0
}

fn world_angle(x: Option<f64>, y: Option<f64>) -> Option<f64> {
	let (x, y) = (x?, y?);
	if x.abs() < 1e-9 && y.abs() < 1e-9 {
		return None;
	}
	Some(y.atan2(x).to_degrees().rem_euclid(360.0))
}

/// One line of the agent's trace: the update the script had set, the clock, the angles and whether the aim input was on.
struct TraceLine {
	nanoseconds: i64,
	update: i64,
	angles: Vec<f64>,
	bones: Vec<f64>,
	aiming: bool,
}

fn trace_lines(agent_folder: &str) -> Option<Vec<TraceLine>> {
	let path = repo_root()
		.join(".local/oracle-hooks/out")
		.join(agent_folder)
		.join("trace.jsonl");
	let text = std::fs::read_to_string(path).ok()?;
	let numbers = |value: &Value| -> Vec<f64> {
		let mut out = Vec::new();
		collect_numbers(value, &mut out);
		out
	};
	Some(
		text.lines()
			.filter_map(|line| serde_json::from_str::<Value>(line).ok())
			.filter_map(|line| {
				Some(TraceLine {
					nanoseconds: line["t"].as_i64()?,
					update: line["n"].as_f64()? as i64,
					angles: numbers(&line["a"]),
					bones: numbers(&line["b"]),
					aiming: line["aim"].as_bool().unwrap_or(false),
				})
			})
			.collect(),
	)
}

fn collect_numbers(value: &Value, out: &mut Vec<f64>) {
	match value {
		Value::Number(number) => out.extend(number.as_f64()),
		Value::Array(items) => items.iter().for_each(|item| collect_numbers(item, out)),
		_ => {}
	}
}

/// The settled pose each update made: the agent's line whose state then stayed for at least [`MIN_DWELL_NANOSECONDS`] (the longest one of the update).
fn settled_poses(lines: Vec<TraceLine>) -> BTreeMap<i64, StockPose> {
	let mut runs: Vec<TraceLine> = Vec::new();
	for line in lines {
		let same = runs
			.last()
			.is_some_and(|last| last.angles == line.angles && last.bones == line.bones);
		if !same {
			runs.push(line);
		}
	}
	let mut poses: BTreeMap<i64, (i64, StockPose)> = BTreeMap::new();
	for pair in runs.windows(2) {
		let dwell = pair[1].nanoseconds - pair[0].nanoseconds;
		if dwell < MIN_DWELL_NANOSECONDS || pair[0].angles.len() < 6 {
			continue;
		}
		if poses
			.get(&pair[0].update)
			.is_some_and(|(longest, _)| *longest >= dwell)
		{
			continue;
		}
		poses.insert(pair[0].update, (dwell, pose_of(&pair[0])));
	}
	poses
		.into_iter()
		.map(|(update, (_, pose))| (update, pose))
		.collect()
}

fn pose_of(line: &TraceLine) -> StockPose {
	let degrees = |index: usize| line.angles[index].to_degrees();
	StockPose {
		body: degrees(0).rem_euclid(360.0),
		wanted: degrees(1).rem_euclid(360.0),
		twist: degrees(2),
		shoulder_twist: degrees(3),
		target_twist: wrap_degrees(degrees(4)),
		maximum_twist: degrees(5),
		aiming: line.aiming,
	}
}

/// The pose the Lua reads of update `n` belong to: normally the one the update before made; when the update ran just after the script's marker
/// moved the pose is filed one update later (or earlier), so the neighbour whose body plus twist equals the Lua look vector is taken when the usual
/// one does not.
fn pose_read_at(poses: &BTreeMap<i64, StockPose>, n: i64, look: Option<f64>) -> Option<StockPose> {
	if let Some(look) = look {
		for k in [n - 1, n, n - 2] {
			if let Some(pose) = poses
				.get(&k)
				.filter(|pose| wrap_degrees(look - pose.look()).abs() < LOOK_MATCH_DEGREES)
			{
				return Some(*pose);
			}
		}
	}
	poses.get(&(n - 1)).copied()
}

/// Reads one run of the probe with its agent trace: `None` when the run or the trace is not on this machine.
pub fn read_run(motion_run: &str, agent_folder: &str) -> Option<StockCases> {
	let path: PathBuf = repo_root()
		.join(".local/motion")
		.join(motion_run)
		.join("mod_output.jsonl");
	let text = std::fs::read_to_string(path).ok()?;
	let poses = settled_poses(trace_lines(agent_folder)?);
	let mut cases = StockCases::new();
	let mut rows: BTreeMap<(String, u64), (Option<f64>, bool)> = BTreeMap::new();
	for line in text.lines() {
		let Ok(value) = serde_json::from_str::<Value>(line) else {
			continue;
		};
		let (Some(tag), Some(n)) = (value["tag"].as_str(), value["n"].as_u64()) else {
			continue;
		};
		if value["kind"] == "row" {
			let player = &value["p"];
			let forward = world_angle(player["fx"].as_f64(), player["fy"].as_f64());
			let aiming = player["flags"]["isAiming"].as_bool().unwrap_or(false);
			rows.insert((tag.to_owned(), n), (forward, aiming));
			continue;
		}
		let case = cases.entry(tag.to_owned()).or_default();
		if value["ev"] == "cs" {
			let look = world_angle(value["lx"].as_f64(), value["ly"].as_f64());
			case.updates.insert(
				n,
				StockUpdate {
					place: (value["x"].as_f64()?, value["y"].as_f64()?),
					block: (value["bx"].as_i64()? as i32, value["by"].as_i64()? as i32),
					look,
					aim: world_angle(value["ax"].as_f64(), value["ay"].as_f64()),
					see: value["see"].as_str()?.to_owned(),
					could: value["could"].as_str()?.to_owned(),
					pose: pose_read_at(&poses, n as i64, look),
					forward: None,
					aiming: false,
				},
			);
		} else if let Some(name) = value["ev"].as_str() {
			case.events.push((name.to_owned(), n));
		}
	}
	for ((tag, n), (forward, aiming)) in rows {
		if let Some(update) = cases
			.get_mut(&tag)
			.and_then(|case| case.updates.get_mut(&n))
		{
			update.forward = forward;
			update.aiming = aiming;
		}
	}
	cases.retain(|_, case| !case.updates.is_empty());
	Some(cases)
}

/// All the cases of the three runs, or `None` (with a message on the error stream) when one of them is not on this machine.
pub fn read_all_runs() -> Option<StockCases> {
	let mut all = StockCases::new();
	for (motion_run, agent_folder) in RUNS {
		let Some(cases) = read_run(motion_run, agent_folder) else {
			eprintln!(
				"skipped: the face probe run {motion_run} with its agent trace {agent_folder} is not on this machine"
			);
			return None;
		};
		all.extend(cases);
	}
	Some(all)
}
