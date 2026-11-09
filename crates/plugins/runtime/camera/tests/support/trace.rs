//! The rows of the oracle's camera trace (`tests/oracle/camera/camlib.lua`, golden run `camsuite3`, not committed).

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde_json::Value;

const GOLDEN_TRACE: &str = ".local/golden/camera/camsuite3/mod_output.jsonl";
/// The runs of `tests/oracle/camera/walkpan.lua` are kept by the motion runner under `.local/motion/`, one directory per run.
const WALKPAN_RUNS: &str = ".local/motion";
const WALKPAN_RUN_PREFIX: &str = "camera-walkpan-";

/// One line of the trace: the camera numbers at one event of one frame.
#[derive(Debug, Clone)]
pub struct Row {
	pub src: String,
	pub ms: f64,
	pub px: f64,
	pub py: f64,
	pub pz: f64,
	pub ox: i32,
	pub oy: i32,
	pub rx: i32,
	pub ry: i32,
	pub zoom: f32,
	pub tz: f32,
	pub aim: bool,
	pub mx: f32,
	pub my: f32,
	pub render_offset: f32,
}

/// The place of the golden trace, or `None` when `.local` is missing on this machine.
pub fn golden_path() -> Option<PathBuf> {
	let path = pz_core::local_config::repo_root().join(GOLDEN_TRACE);
	path.is_file().then_some(path)
}

fn number(
	line: &Value,
	key: &str,
) -> f64 {
	line.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

/// The trace of the newest run of the walking aim legs (`walkpan.lua`), or `None` when none is on this machine.
pub fn walkpan_path() -> Option<PathBuf> {
	let runs = pz_core::local_config::repo_root().join(WALKPAN_RUNS);
	let mut found: Vec<PathBuf> = std::fs::read_dir(runs)
		.ok()?
		.filter_map(Result::ok)
		.filter(|entry| entry.file_name().to_string_lossy().starts_with(WALKPAN_RUN_PREFIX))
		.map(|entry| entry.path().join("mod_output.jsonl"))
		.filter(|path| path.is_file())
		.collect();
	found.sort();
	found.pop()
}

/// Every camera row of the trace, by tag, in file order. `None` (with a message) when the golden run is not on this machine.
pub fn load_rows() -> Option<BTreeMap<String, Vec<Row>>> {
	let Some(path) = golden_path() else {
		println!("SKIP: {GOLDEN_TRACE} is missing on this machine; nothing was compared");
		return None;
	};
	Some(rows_of_file(&path))
}

/// Every camera row of the walking aim legs, by tag. `None` (with a message) when no run of them is on this machine.
pub fn load_walkpan_rows() -> Option<BTreeMap<String, Vec<Row>>> {
	let Some(path) = walkpan_path() else {
		println!(
			"SKIP: no {WALKPAN_RUN_PREFIX}* run under {WALKPAN_RUNS} on this machine; nothing was compared"
		);
		return None;
	};
	Some(rows_of_file(&path))
}

fn rows_of_file(path: &std::path::Path) -> BTreeMap<String, Vec<Row>> {
	let text = std::fs::read_to_string(path).expect("the golden trace can be read");
	let mut by_tag: BTreeMap<String, Vec<Row>> = BTreeMap::new();
	for text_line in text.lines().filter(|line| line.contains("\"cam\"")) {
		let line: Value = serde_json::from_str(text_line).expect("a trace line is JSON");
		if line.get("kind").and_then(Value::as_str) != Some("cam") {
			continue;
		}
		let tag = line["tag"].as_str().unwrap_or_default().to_owned();
		by_tag.entry(tag).or_default().push(Row {
			src: line["src"].as_str().unwrap_or_default().to_owned(),
			ms: number(&line, "ms"),
			px: number(&line, "px"),
			py: number(&line, "py"),
			pz: number(&line, "pz"),
			ox: number(&line, "ox") as i32,
			oy: number(&line, "oy") as i32,
			rx: number(&line, "rx") as i32,
			ry: number(&line, "ry") as i32,
			zoom: number(&line, "zoom") as f32,
			tz: number(&line, "tz") as f32,
			aim: number(&line, "aim") != 0.0,
			mx: number(&line, "mx") as f32,
			my: number(&line, "my") as f32,
			render_offset: number(&line, "oy_chr") as f32,
		});
	}
	by_tag
}

/// The rows of one event of one tag (`"post"`, `"tick"`, ...), in order.
pub fn at_event<'a>(
	rows: &'a BTreeMap<String, Vec<Row>>,
	tag: &str,
	event: &str,
) -> Vec<&'a Row> {
	rows.get(tag).map_or_else(Vec::new, |rows| rows.iter().filter(|r| r.src == event).collect())
}

/// The mean time between frames of a tag in seconds, from the post-render rows.
pub fn mean_frame_seconds(posts: &[&Row]) -> f64 {
	let spans = posts.windows(2).map(|pair| pair[1].ms - pair[0].ms);
	let (sum, count) = spans.fold((0.0, 0), |(sum, count), span| (sum + span, count + 1));
	sum / f64::from(count.max(1)) / 1000.0
}

/// The first event line of the trace with this `ev` name (`size_1600`, `sizes`, ...).
pub fn load_event(name: &str) -> Option<Value> {
	let text = std::fs::read_to_string(golden_path()?).ok()?;
	let needle = format!("\"ev\": \"{name}\"");
	text.lines()
		.filter(|line| line.contains(&needle))
		.filter_map(|line| serde_json::from_str::<Value>(line).ok())
		.find(|line| line.get("ev").and_then(Value::as_str) == Some(name))
}
