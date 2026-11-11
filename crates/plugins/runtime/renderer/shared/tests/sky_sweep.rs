//! The ground law of `spec/render/lighting.md` Li10 on the oracle's sweep (`r_lt_sweep`, run `lt-e8`: 87 states, ambient 0 to 0.7 in steps of 0.025 at night
//! strength 0, 0.5 and 1, a white climate colour): the sky light our renderer makes of each phase's climate overrides is the colour the stock's squares read.
//! Skipped, with a note, when the machine has no such run.

use std::collections::BTreeMap;

use pz_core::local_config::repo_root;
use pz_render_shared::lighting::sky::sky_light_of;
use pz_render_shared::rules::RenderRules;
use pz_render_shared::scene::SceneFile;
use serde_json::Value;

const SCENE: &str = "r_lt_sweep";
const RUN: &str = "lt-e8";
/// The ground of a listing: the most common colour of its squares that is not black (the squares are the sky's colour, or black where unseen; the
/// lamps of the doorway house are out of reach of this scene's field). The oracle printed the fractions to four digits, so a byte is the nearest one.
fn ground_of(listing: &Value) -> Option<u8> {
	let mut counts: BTreeMap<u8, usize> = BTreeMap::new();
	for square in listing["squares"].as_array()? {
		let red = (square[4].as_f64()? * 255.0).round() as u8;
		if red > 0 {
			*counts.entry(red).or_default() += 1;
		}
	}
	counts.into_iter().max_by_key(|(_, count)| *count).map(|(red, _)| red)
}

#[test]
fn the_sweep_of_ambient_and_night_gives_the_ground_the_stock_reads() {
	let root = repo_root();
	let Ok(text) = std::fs::read_to_string(
		root.join(".local/golden/screens").join(RUN).join("mod_output.jsonl"),
	) else {
		eprintln!("skipped: no run {RUN}");
		return;
	};
	let listings: BTreeMap<usize, Value> = text
		.lines()
		.filter(|line| line.starts_with('{'))
		.filter_map(|line| serde_json::from_str::<Value>(line).ok())
		.filter(|row| row["kind"] == "vis" && row["scene"] == SCENE)
		.filter_map(|row| Some((row["phase"].as_u64()? as usize, row)))
		.collect();
	let scene = SceneFile::from_path(
		&root.join("tools/oracle/screen_scenes").join(format!("{SCENE}.json")),
	)
	.expect("the scene file");
	let (mut compared, mut equal) = (0, 0);
	for (index, shot) in scene.shots().iter().enumerate() {
		let Some(ground) = listings.get(&(index + 1)).and_then(ground_of) else {
			continue;
		};
		let ours = sky_light_of(shot, &RenderRules::FAITHFUL);
		compared += 1;
		let same = ours.red == ground && ours.green == ground && ours.blue == ground;
		equal += usize::from(same);
		if !same {
			eprintln!(
				"{}: ours {ours:?}, stock {ground}, climate {:?}",
				shot.shot_name, shot.climate
			);
		}
	}
	eprintln!("{equal} of {compared} states equal");
	assert_eq!(compared, 87, "the 87 phases of the sweep");
	assert_eq!(equal, compared, "Li10: every state of the sweep");
}
