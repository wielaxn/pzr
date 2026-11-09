//! The walk, run, sprint and sneak speeds against the legs of the stock camera suite (golden run `camsuite3`, checker
//! `tests/oracle/camera/check_speeds.py`): the steady speed between 1.5 s after the start and the end of the key hold, from the player's
//! place at every update event. Skipped with a message when the golden run is not on this machine.

use std::collections::BTreeMap;
use std::io::Write;

use pz_core::local_config::repo_root;
use pz_player::logic::gait::Gait;
use pz_player::logic::speed::{SpeedInputs, steady_speed as engine_speed};
use serde_json::Value;

const GOLDEN_TRACE: &str = ".local/golden/camera/camsuite3/mod_output.jsonl";
/// The engine's steady speed of a gait for the neutral player (walk variable 0.8, run variable 0.65, nothing hurt).
fn squares_per_second(
	gait: Gait,
	sneaking: bool,
) -> f64 {
	engine_speed(&SpeedInputs {
		gait,
		sneaking,
		walk_variable: 0.8,
		run_variable: 0.65,
		walk_injury: 0.0,
	})
}

/// The checker's sample: the speed over this many updates.
const UPDATES_PER_SAMPLE: usize = 10;
/// A leg passes within this share of the speed (the checker's bound).
const WITHIN: f64 = 0.03;

struct Tick {
	ms: f64,
	x: f64,
	y: f64,
}

fn legs() -> Option<BTreeMap<String, Vec<Tick>>> {
	let path = repo_root().join(GOLDEN_TRACE);
	let text = std::fs::read_to_string(path).ok()?;
	let mut legs: BTreeMap<String, Vec<Tick>> = BTreeMap::new();
	for text_line in text.lines().filter(|line| line.contains("\"cam\"")) {
		let line: Value = serde_json::from_str(text_line).ok()?;
		let tag = line["tag"].as_str().unwrap_or_default();
		if line["kind"] != "cam" || !tag.starts_with("f_") || line["src"] != "tick" {
			continue;
		}
		legs.entry(tag.to_owned()).or_default().push(Tick {
			ms: line["ms"].as_f64()?,
			x: line["px"].as_f64()?,
			y: line["py"].as_f64()?,
		});
	}
	Some(legs)
}

/// The checker's steady speed of a leg: the median of the samples taken after the leg has reached half its top speed plus 1.5 s, and
/// that are at least 0.6 of the top speed.
fn steady_speed(ticks: &[Tick]) -> Option<f64> {
	let samples: Vec<(f64, f64)> = (0..ticks.len().saturating_sub(UPDATES_PER_SAMPLE))
		.step_by(UPDATES_PER_SAMPLE)
		.map(|i| {
			let (a, b) = (&ticks[i], &ticks[i + UPDATES_PER_SAMPLE]);
			(b.ms, (b.x - a.x).hypot(b.y - a.y) / ((b.ms - a.ms) / 1000.0))
		})
		.collect();
	let top = samples.iter().map(|s| s.1).fold(0.0, f64::max);
	if top < 0.5 {
		return None;
	}
	let first = samples.iter().find(|s| s.1 > 0.5 * top)?.0;
	let mut steady: Vec<f64> =
		samples.iter().filter(|s| s.0 >= first + 1500.0 && s.1 >= 0.6 * top).map(|s| s.1).collect();
	steady.sort_by(f64::total_cmp);
	steady.get(steady.len() / 2).copied()
}

fn report(line: Value) {
	if let Ok(path) = std::env::var("PZR_CAMERA_REPORT") {
		let mut file = std::fs::OpenOptions::new()
			.create(true)
			.append(true)
			.open(path)
			.expect("the report opens");
		writeln!(file, "{line}").expect("the report line is written");
	}
}

/// Spec movement-combat M4: the speeds of the engine's gaits against the legs of the suite.
#[test]
fn the_gait_speeds_are_the_stock_clients() {
	let Some(legs) = legs() else {
		println!("SKIP: {GOLDEN_TRACE} is missing on this machine; nothing was compared");
		report(serde_json::json!({"skipped": "the golden camera trace is missing"}));
		return;
	};
	for (tag, gait) in [
		("f_walk_n", Gait::Walk),
		("f_walk_e", Gait::Walk),
		("f_run_n", Gait::Run),
		("f_sprint_n", Gait::Sprint),
	] {
		let measured = steady_speed(&legs[tag]).expect("a steady stretch");
		let ours = squares_per_second(gait, false);
		let ok = (measured - ours).abs() / ours < WITHIN;
		let detail =
			format!("{tag}: the suite read {measured:.3} squares a second, the engine {ours:.3}");
		println!(
			"{} speed {detail}",
			if ok {
				"PASS"
			} else {
				"FAIL"
			}
		);
		report(serde_json::json!({"name": format!("speed {tag}"), "ok": ok, "detail": detail}));
		assert!(ok, "{detail}");
	}
	// Open question render.camera.sneak.001: the suite's sneak legs read about 10 percent above client-rates G7, which was taken at
	// endurance level 2. The engine uses the speed measured at full endurance (player-locomotion PL-V1), which the suite agrees with.
	for (tag, gait) in [("f_sneak_n", Gait::Walk), ("f_sneakrun_n", Gait::Run)] {
		let measured = steady_speed(&legs[tag]).expect("a steady stretch");
		let ours = squares_per_second(gait, true);
		let ok = (measured - ours).abs() / ours < WITHIN;
		let detail =
			format!("{tag}: the suite read {measured:.3} squares a second, the engine {ours:.3}");
		println!(
			"{} speed {detail}",
			if ok {
				"PASS"
			} else {
				"FAIL"
			}
		);
		report(serde_json::json!({"name": format!("speed {tag}"), "ok": ok, "detail": detail}));
		assert!(ok, "{detail}");
	}
}
