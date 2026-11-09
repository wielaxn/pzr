//! The crawler of the locomotion trace `anim_loco2` (`crawler_walk`, 300 rows): it turns in place on the crawl-turn clip while the root layer
//! of its walk state has no node (the move node needs no turn), then crawls. The stock's zombie animator stepped once in 16 client updates
//! (0.267 s) there, which the rig stands for (animation-state AS-T14).

mod support;

use pz_animation::AnimationVariables;
use serde_json::Value;
use support::{Rig, locomotion_trace, media};

const TURN_CLIP: &str = "Zombie_Crawl02TurnR";
const CRAWL_CLIP: &str = "Zombie_Crawl";
/// Client updates between two steps of the stock's zombie animator, and the row of the first step that shows a track.
const STEP_UPDATES: usize = 16;
const FIRST_TRACK_ROW: usize = 19;
/// The step (counting the first as 1) in which the stock cleared the turn: row 179.
const TURN_ENDS_AT_STEP: usize = 11;

fn weight_in(
	list: &[(String, f32)],
	name: &str,
) -> f32 {
	list.iter()
		.find(|(known, _)| known.eq_ignore_ascii_case(name))
		.map_or(0.0, |(_, weight)| *weight)
}

fn recorded_weights(row: &Value) -> Vec<(String, f32)> {
	row["tr"]
		.as_array()
		.unwrap()
		.iter()
		.map(|t| (t[2].as_str().unwrap().to_owned(), t[4].as_f64().unwrap() as f32))
		.collect()
}

#[test]
fn the_crawler_turns_in_place_then_crawls() {
	let (Some(media), Some(trace)) = (media(), locomotion_trace()) else {
		return;
	};
	let rows: Vec<&Value> = trace.iter().filter(|row| row["tag"] == "crawler_walk").collect();
	let mut rig = Rig::new(&media, &["zombie-crawler"], &["Zombie"]);
	rig.set_update_rate(60.0 / STEP_UPDATES as f64);
	let mut variables = AnimationVariables::default();
	variables.set_text("zombieWalkType", rows[0]["zwt"].as_str().unwrap());
	variables.set_flag("bCrawling", true);
	variables.set_flag("bMoving", false);
	variables.set_text("TurnDirection", "");
	let actor = rig.spawn("zombie-crawler", variables);
	rig.tick();
	let mut worst: f32 = 0.0;
	let mut steps = 0;
	for step in 1..=17 {
		{
			let mut variables = rig.variables(actor);
			variables.set_flag("bMoving", true);
			variables.set_text(
				"TurnDirection",
				if step < TURN_ENDS_AT_STEP {
					"right"
				} else {
					""
				},
			);
		}
		rig.tick();
		let row = rows[FIRST_TRACK_ROW + STEP_UPDATES * (step - 1)];
		let (ours, recorded) = (rig.clip_weights(actor), recorded_weights(row));
		for clip in [TURN_CLIP, CRAWL_CLIP] {
			let miss = (weight_in(&ours, clip) - weight_in(&recorded, clip)).abs();
			if miss > 0.03 {
				eprintln!(
					"step {step} {clip}: ours {} stock {}",
					weight_in(&ours, clip),
					weight_in(&recorded, clip)
				);
			}
			worst = worst.max(miss);
		}
		steps += 1;
	}
	eprintln!("crawler: {steps} steps, worst weight error {worst:.3}");
	assert!(worst < 0.03, "{worst}");
}
